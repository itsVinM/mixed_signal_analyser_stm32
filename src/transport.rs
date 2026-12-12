//! Transport abstraction shared by the bench CLI and the scenario replayer.
//!
//! `SimulatedUart` is a deterministic, hardware-free device: scenario files
//! declare exactly which bytes come back, so the same YAML replays identically
//! on a laptop, in CI, and on the bench.

use std::collections::VecDeque;
use std::io::ErrorKind;
use std::time::Duration;

use serialport::SerialPort;

use crate::bus::{self, BusKind};

pub trait Transport {
    fn write(&mut self, bytes: &[u8]) -> Result<(), String>;
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, String>;
}

#[derive(Debug, Default)]
pub struct SimulatedUart {
    /// Bus transactions, kept intact so CAN/I²C chunk indices survive the trip.
    packets: VecDeque<Vec<u8>>,
    /// Bytes the device saw after bus unmapping. Handy for assertions.
    pub device_rx: Vec<u8>,
}

impl SimulatedUart {
    pub fn new() -> Self {
        Self::default()
    }

    /// Take all queued transactions, preserving bus packet boundaries.
    pub fn drain_packets(&mut self) -> Vec<Vec<u8>> {
        self.packets.drain(..).collect()
    }

    /// Exchange one transaction through the selected bus variant.
    ///
    /// Host bytes are mapped to bus transactions, unmapped on the device side,
    /// and the declared response is mapped back before the host reads it. This
    /// exercises the same chunking code the real HIL adapter uses.
    pub fn exchange(
        &mut self,
        bus_kind: BusKind,
        tx: &[u8],
        rx: &[u8],
    ) -> Result<Vec<u8>, String> {
        let tx_packets = bus::map(bus_kind, tx);
        self.device_rx.extend(bus::unmap(bus_kind, &tx_packets)?);

        let rx_packets = bus::map(bus_kind, rx);
        self.packets.extend(rx_packets.iter().cloned());
        bus::unmap(bus_kind, &rx_packets)
    }
}

impl Transport for SimulatedUart {
    fn write(&mut self, bytes: &[u8]) -> Result<(), String> {
        self.device_rx.extend_from_slice(bytes);
        Ok(())
    }

    fn read(&mut self, buf: &mut [u8]) -> Result<usize, String> {
        let mut n = 0;
        while n < buf.len() {
            let Some(packet) = self.packets.pop_front() else {
                break;
            };
            if n + packet.len() > buf.len() {
                return Err("simulated UART read buffer too small".to_string());
            }
            buf[n..n + packet.len()].copy_from_slice(&packet);
            n += packet.len();
        }
        Ok(n)
    }
}

pub struct SerialTransport {
    port: Box<dyn SerialPort>,
}

impl SerialTransport {
    pub fn open(path: &str, baud: u32, timeout: Duration) -> Result<Self, String> {
        let port = serialport::new(path, baud)
            .timeout(timeout)
            .exclusive(false)
            .open()
            .map_err(|e| format!("failed to open {path}: {e}"))?;
        Ok(Self { port })
    }

    /// Clone the underlying port for a reader thread.
    pub fn try_clone(&self) -> Result<Self, String> {
        let port = self
            .port
            .try_clone()
            .map_err(|e| format!("failed to clone serial port: {e}"))?;
        Ok(Self { port })
    }
}

impl Transport for SerialTransport {
    fn write(&mut self, bytes: &[u8]) -> Result<(), String> {
        use std::io::Write;
        self.port
            .write_all(bytes)
            .and_then(|()| self.port.flush())
            .map_err(|e| format!("serial write failed: {e}"))
    }

    fn read(&mut self, buf: &mut [u8]) -> Result<usize, String> {
        use std::io::Read;
        match self.port.read(buf) {
            Ok(n) => Ok(n),
            Err(e) if e.kind() == ErrorKind::TimedOut => Ok(0),
            Err(e) => Err(format!("serial read failed: {e}")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simulated_uart_is_deterministic() {
        let mut a = SimulatedUart::new();
        let mut b = SimulatedUart::new();
        let tx = [0x7E, 0x00, 0x02, 0x7D];
        let rx = [0x7E, 0x00, 0x83, 0x80];
        assert_eq!(
            a.exchange(BusKind::Can, &tx, &rx).unwrap(),
            b.exchange(BusKind::Can, &tx, &rx).unwrap()
        );

        let mut queued = SimulatedUart::new();
        queued.packets.push_back(vec![0xAA, 0xBB]);
        assert_eq!(queued.drain_packets(), [vec![0xAA, 0xBB]]);
    }
}
