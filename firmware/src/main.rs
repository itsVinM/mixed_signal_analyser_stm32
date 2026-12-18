#![no_std]
#![no_main]

use defmt::info;
use defmt_rtt as _;
use embassy_executor::Spawner;
use embassy_stm32::rcc::{APBPrescaler, Pll, PllMul, PllPDiv, PllPreDiv, PllSource, Sysclk};
use embassy_stm32::Config;
use panic_probe as _;

#[cfg(feature = "analog")]
use embassy_stm32::usart::{Config as UartConfig, Uart};

#[cfg(feature = "analog")]
mod analog;

#[cfg(feature = "digital")]
mod digital;

#[cfg(all(feature = "analog", feature = "digital"))]
compile_error!("analog and digital both need TIM3/PA6; enable only one");

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let mut config = Config::default();
    config.rcc.pll = Some(Pll {
        prediv: PllPreDiv::Div8,   // M=8
        mul: PllMul::Mul168,       // N=168
        divp: Some(PllPDiv::Div4), // P=4 -> 84 MHz
        divq: None,
        divr: None,
    });
    config.rcc.pll_src = PllSource::Hsi;
    config.rcc.sys = Sysclk::Pll1P;
    config.rcc.apb1_pre = APBPrescaler::Div2; // 84/2 = 42 MHz, timer clock 84 MHz
    config.rcc.apb2_pre = APBPrescaler::Div1; // 84/1 = 84 MHz

    let p = embassy_stm32::init(config);
    info!("booting...");

    #[cfg(feature = "analog")]
    {
        let mut uart_cfg = UartConfig::default();
        uart_cfg.baudrate = analog::BAUD;

        let mut uart = Uart::new_blocking(p.USART2, p.PA3, p.PA2, uart_cfg).unwrap();
        info!("analog capture mode: USART2 921600 8N1");
        analog::run(p.ADC1, p.DMA2_CH0, p.PA0, p.PA1, p.TIM3, &mut uart).await;
    }

    #[cfg(feature = "digital")]
    {
        let pwm_task = digital::pwm_task(p.TIM1, p.PA8, p.PA9, p.PA10, p.PA11)
            .expect("failed to create PWM task");
        _spawner.spawn(pwm_task);

        let capture_task =
            digital::capture_task(p.TIM3, p.PA6).expect("failed to create capture task");
        _spawner.spawn(capture_task);
    }

    #[cfg(not(any(feature = "analog", feature = "digital")))]
    {
        info!("WARNING: no features enabled");
        loop {}
    }
}
