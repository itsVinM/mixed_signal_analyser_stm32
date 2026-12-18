//! v1 data path: one-shot, two-channel ADC capture and UART dump.
//!
//! The host sends `S`. The firmware captures [`PAIRS`] sample pairs
//! (PA0/PA1) at [`RATE_HZ`] into a static 32 KiB buffer, then writes one
//! fixed-length framed block over USART2 (PA2/PA3, 921600 8N1).
//!
//! There is no trigger and no streaming. `P` replies with `PONG`.
//!
//! Sampling is paced by TIM3 update events (TRGO -> ADC1 regular trigger).
//! TIM2 is reserved by the `time-driver-tim2` feature, so TIM3 is free here.

use defmt::{info, warn};
use embassy_stm32::adc::vals::Exten;
use embassy_stm32::adc::{Adc, AdcChannel, AnyAdcChannel, RegularAdcTrigger, SampleTime};
use embassy_stm32::mode::Blocking;
use embassy_stm32::timer::low_level::{MasterMode, RoundTo, Timer as LowLevelTimer};
use embassy_stm32::triggers::TIM3_TRGO;
use embassy_stm32::usart::Uart;
use embassy_stm32::{bind_interrupts, dma, peripherals, Peri};
use shared::frame::{self, Header};

bind_interrupts!(struct Irqs {
    DMA2_STREAM0 => dma::InterruptHandler<peripherals::DMA2_CH0>;
});

pub const BAUD: u32 = 921_600;
pub const RATE_HZ: u32 = 10_000;

/// Sample pairs sent in one frame. 8192 pairs * 4 bytes = 32 KiB payload.
const PAIRS: usize = 8_192;

/// DMA ring, in `u16` elements. Holds 4096 pairs.
const RING_LEN: usize = 8_192;

/// `RingBufferedAdc::read` requires exactly half the ring capacity.
const CHUNK_LEN: usize = RING_LEN / 2;

/// Number of half-ring reads needed to fill the payload.
const CHUNKS: usize = PAIRS * 2 / CHUNK_LEN;

static mut ADC_RING: [u16; RING_LEN] = [0; RING_LEN];
static mut ADC_DUMP: [u16; PAIRS * 2] = [0; PAIRS * 2];

pub async fn run<'d>(
    adc: Peri<'static, peripherals::ADC1>,
    dma: Peri<'static, peripherals::DMA2_CH0>,
    mut pin0: Peri<'static, peripherals::PA0>,
    mut pin1: Peri<'static, peripherals::PA1>,
    tim3: Peri<'static, peripherals::TIM3>,
    uart: &mut Uart<'d, Blocking>,
) -> ! {
    let channel0: AnyAdcChannel<peripherals::ADC1> = pin0.degrade_adc();
    let channel1: AnyAdcChannel<peripherals::ADC1> = pin1.degrade_adc();

    let ring_buf = unsafe {
        core::slice::from_raw_parts_mut(core::ptr::addr_of_mut!(ADC_RING) as *mut u16, RING_LEN)
    };

    let mut ring = Adc::new(adc).into_ring_buffered(
        dma,
        ring_buf,
        Irqs,
        [
            (channel0, SampleTime::Cycles15),
            (channel1, SampleTime::Cycles15),
        ]
        .into_iter(),
        RegularAdcTrigger::from(TIM3_TRGO, Exten::RisingEdge),
    );

    // 100 us update period -> 10 kHz sample pairs. Keep the timer alive for as
    // long as the capture loop runs: dropping it would disable the clock.
    let _timer = LowLevelTimer::new(tim3);
    _timer.set_master_mode(MasterMode::Update);
    _timer.set_period_us(1_000_000 / RATE_HZ, RoundTo::Faster);
    _timer.start();

    if uart.blocking_write(b"READY\n").is_err() {
        warn!("USART2 write failed while sending READY");
    } else {
        info!("capture ready: {} pairs @ {} Hz", PAIRS, RATE_HZ);
    }

    let mut chunk = [0u16; CHUNK_LEN];
    let mut dma_overrun_events = 0u32;

    loop {
        let mut cmd = [0u8; 1];
        if uart.blocking_read(&mut cmd).is_err() {
            warn!("USART2 command read failed");
            continue;
        }

        match cmd[0] {
            b'S' => {
                match capture(&mut ring, &mut chunk).await {
                    Ok(()) => {}
                    Err(CaptureError::DmaOverrun { completed_chunks }) => {
                        dma_overrun_events = dma_overrun_events.saturating_add(1);
                        warn!(
                            "DMA ring overrun after {} complete chunks; overrun events={}; exact lost-sample count is unavailable",
                            completed_chunks, dma_overrun_events
                        );
                        crate::diagnostics::report_stack_watermark();
                        continue;
                    }
                    Err(CaptureError::UnexpectedChunkLength { actual }) => {
                        warn!(
                            "DMA returned an unexpected chunk length: {} (expected {})",
                            actual, CHUNK_LEN
                        );
                        crate::diagnostics::report_stack_watermark();
                        continue;
                    }
                }

                let payload = unsafe {
                    core::slice::from_raw_parts(
                        core::ptr::addr_of!(ADC_DUMP) as *const u8,
                        PAIRS * 2 * core::mem::size_of::<u16>(),
                    )
                };

                let header = Header {
                    flags: 0,
                    n_pairs: PAIRS as u16,
                    rate_hz: RATE_HZ,
                };
                let crc = frame::expected_crc(&header, payload);
                let raw = header.encode(crc);

                if uart.blocking_write(&raw).is_err() {
                    warn!("USART2 write failed while sending capture header");
                    continue;
                }

                let mut payload_sent = 0;
                let mut payload_complete = true;
                for part in payload.chunks(1024) {
                    if uart.blocking_write(part).is_err() {
                        warn!(
                            "USART2 payload write failed after {=usize} complete bytes",
                            payload_sent
                        );
                        payload_complete = false;
                        break;
                    }
                    payload_sent += part.len();
                }
                if !payload_complete {
                    continue;
                }

                if uart.blocking_flush().is_err() {
                    warn!("USART2 flush failed after capture payload");
                    continue;
                }
                crate::diagnostics::report_stack_watermark();
                info!(
                    "sent {} pairs; DMA overrun events since boot={}",
                    PAIRS, dma_overrun_events
                );
            }
            b'P' => {
                if uart.blocking_write(b"PONG\n").is_err() {
                    warn!("USART2 write failed while sending PONG");
                }
            }
            other => warn!("unknown command {=u8}", other),
        }
    }
}

enum CaptureError {
    DmaOverrun { completed_chunks: usize },
    UnexpectedChunkLength { actual: usize },
}

async fn capture(
    ring: &mut embassy_stm32::adc::RingBufferedAdc<
        '_,
        <peripherals::ADC1 as embassy_stm32::adc::BasicInstance>::Regs,
    >,
    chunk: &mut [u16; CHUNK_LEN],
) -> Result<(), CaptureError> {
    ring.stop();
    ring.clear();
    ring.start();

    for i in 0..CHUNKS {
        let n = match ring.read(chunk).await {
            Ok(n) => n,
            Err(_) => {
                ring.stop();
                return Err(CaptureError::DmaOverrun {
                    completed_chunks: i,
                });
            }
        };
        if n != CHUNK_LEN {
            ring.stop();
            return Err(CaptureError::UnexpectedChunkLength { actual: n });
        }

        unsafe {
            let dst = (core::ptr::addr_of_mut!(ADC_DUMP) as *mut u16).add(i * CHUNK_LEN);
            core::ptr::copy_nonoverlapping(chunk.as_ptr(), dst, n);
        }
    }

    ring.stop();
    Ok(())
}
