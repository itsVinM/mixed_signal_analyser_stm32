//! Transport variants for the same wire protocol.
//!
//! The firmware on the Nucleo talks raw UART today. A HIL rig often has to
//! reach the DUT over a different bus though, so this module defines a small,
//! deterministic mapping from the byte stream to bus transactions and back.
//! It is used by the scenario replayer to exercise UART, CAN, SPI and I²C
//! without owning a board for each variant.

use serde::Deserialize;

/// Classic CAN carries at most 8 data bytes; one byte is spent on the chunk
/// index, leaving 7 payload bytes per frame.
pub const CAN_DATA: usize = 7;
/// I²C transactions are kept short; byte 0 is the device address, byte 1 the
/// chunk index, leaving 15 payload bytes per transaction.
pub const I2C_DATA: usize = 15;
pub const I2C_ADDR: u8 = 0x42;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BusKind {
    #[default]
    Uart,
    Can,
    Spi,
    I2c,
}

impl BusKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Uart => "uart",
            Self::Can => "can",
            Self::Spi => "spi",
            Self::I2c => "i2c",
        }
    }
}

impl std::fmt::Display for BusKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Split a wire stream into bus transactions.
pub fn map(bus: BusKind, stream: &[u8]) -> Vec<Vec<u8>> {
    match bus {
        BusKind::Uart | BusKind::Spi => vec![stream.to_vec()],
        BusKind::Can => stream
            .chunks(CAN_DATA)
            .enumerate()
            .map(|(index, chunk)| {
                let mut packet = Vec::with_capacity(1 + chunk.len());
                packet.push(index as u8);
                packet.extend_from_slice(chunk);
                packet
            })
            .collect(),
        BusKind::I2c => stream
            .chunks(I2C_DATA)
            .enumerate()
            .map(|(index, chunk)| {
                let mut packet = Vec::with_capacity(2 + chunk.len());
                packet.extend_from_slice(&[I2C_ADDR, index as u8]);
                packet.extend_from_slice(chunk);
                packet
            })
            .collect(),
    }
}

/// Reassemble a wire stream from bus transactions. Rejects reordered,
/// duplicated or misaddressed chunks instead of silently parsing garbage.
pub fn unmap(bus: BusKind, packets: &[Vec<u8>]) -> Result<Vec<u8>, String> {
    match bus {
        BusKind::Uart | BusKind::Spi => Ok(packets.concat()),
        BusKind::Can => {
            let mut stream = Vec::new();
            for (expected, packet) in packets.iter().enumerate() {
                if expected >= usize::from(u8::MAX) {
                    return Err(format!("too many CAN chunks: {expected}"));
                }
                match packet.split_first() {
                    Some((&index, data)) if index as usize == expected => stream.extend_from_slice(data),
                    Some((&index, _)) => {
                        return Err(format!(
                            "CAN chunk {expected} has index {index}, expected {expected}"
                        ))
                    }
                    None => return Err(format!("CAN chunk {expected} is empty")),
                }
            }
            Ok(stream)
        }
        BusKind::I2c => {
            let mut stream = Vec::new();
            for (expected, packet) in packets.iter().enumerate() {
                if expected >= usize::from(u8::MAX) {
                    return Err(format!("too many I2C chunks: {expected}"));
                }
                match packet.split_first() {
                    Some((&addr, _rest)) if addr != I2C_ADDR => {
                        return Err(format!(
                            "I2C chunk {expected} addressed 0x{addr:02X}, expected 0x{I2C_ADDR:02X}"
                        ))
                    }
                    Some((_, rest)) => match rest.split_first() {
                        Some((&index, data)) if index as usize == expected => {
                            stream.extend_from_slice(data)
                        }
                        Some((&index, _)) => {
                            return Err(format!(
                                "I2C chunk {expected} has index {index}, expected {expected}"
                            ))
                        }
                        None => return Err(format!("I2C chunk {expected} has no index byte")),
                    },
                    None => return Err(format!("I2C chunk {expected} is empty")),
                }
            }
            Ok(stream)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_all_buses() {
        let stream: Vec<u8> = (0..64).map(|i| i as u8).collect();
        for bus in [BusKind::Uart, BusKind::Can, BusKind::Spi, BusKind::I2c] {
            let packets = map(bus, &stream);
            assert_eq!(unmap(bus, &packets).unwrap(), stream, "{bus}");
        }
    }

    #[test]
    fn chunk_bounds_match_bus_limits() {
        let stream = vec![0xA5; 64];
        assert!(map(BusKind::Can, &stream).iter().all(|p| p.len() <= 8));
        assert!(map(BusKind::I2c, &stream).iter().all(|p| p.len() <= 2 + I2C_DATA));
    }

    #[test]
    fn reordered_can_chunks_are_rejected() {
        let packets = map(BusKind::Can, &(0..16).map(|i| i as u8).collect::<Vec<_>>());
        let swapped = [packets[1].clone(), packets[0].clone()];
        assert!(unmap(BusKind::Can, &swapped).is_err());
    }
}
