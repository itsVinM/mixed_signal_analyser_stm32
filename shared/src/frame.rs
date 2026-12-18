//! Wire format for one-shot ADC capture blocks.
//!
//! Frame layout (little-endian):
//!
//! ```text
//! offset  size  field
//!      0     2  magic  A5 5A
//!      2     1  version
//!      3     1  flags
//!      4     2  n_pairs
//!      6     4  rate_hz
//!     10     2  crc16
//!     12     -  payload: n_pairs * (ch0 u16, ch1 u16)
//! ```
//!
//! The CRC is CRC-16/CCITT-FALSE (polynomial 0x1021, init 0xFFFF) over
//! version, flags, n_pairs, rate_hz and the payload. The magic and the CRC
//! field itself are not covered.

pub const MAGIC: [u8; 2] = [0xA5, 0x5A];
pub const VERSION: u8 = 1;
pub const HEADER_LEN: usize = 12;
pub const BYTES_PER_PAIR: usize = 4;
pub const CRC_INIT: u16 = 0xFFFF;

/// Upper bound used when decoding so a corrupt header cannot make the host
/// allocate an unbounded buffer. 16384 pairs = 64 KiB payload.
pub const MAX_PAIRS: u16 = 16_384;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Header {
    pub flags: u8,
    pub n_pairs: u16,
    pub rate_hz: u32,
}

impl Header {
    pub fn payload_len(&self) -> usize {
        self.n_pairs as usize * BYTES_PER_PAIR
    }

    /// Bytes covered by the CRC (everything in the header after the magic).
    pub fn crc_bytes(&self) -> [u8; 8] {
        let mut out = [0u8; 8];
        out[0] = VERSION;
        out[1] = self.flags;
        out[2..4].copy_from_slice(&self.n_pairs.to_le_bytes());
        out[4..8].copy_from_slice(&self.rate_hz.to_le_bytes());
        out
    }

    pub fn encode(&self, crc: u16) -> [u8; HEADER_LEN] {
        let mut out = [0u8; HEADER_LEN];
        out[0..2].copy_from_slice(&MAGIC);
        out[2..10].copy_from_slice(&self.crc_bytes());
        out[10..12].copy_from_slice(&crc.to_le_bytes());
        out
    }

    /// Returns the decoded header and the CRC carried in the frame.
    pub fn decode(raw: &[u8; HEADER_LEN]) -> Option<(Self, u16)> {
        if raw[0..2] != MAGIC || raw[2] != VERSION {
            return None;
        }

        let n_pairs = u16::from_le_bytes([raw[4], raw[5]]);
        let rate_hz = u32::from_le_bytes([raw[6], raw[7], raw[8], raw[9]]);
        let crc = u16::from_le_bytes([raw[10], raw[11]]);

        if n_pairs == 0 || n_pairs > MAX_PAIRS || rate_hz == 0 {
            return None;
        }

        Some((
            Self {
                flags: raw[3],
                n_pairs,
                rate_hz,
            },
            crc,
        ))
    }
}

/// CRC-16/CCITT-FALSE, incremental form.
pub fn crc16_update(mut crc: u16, data: &[u8]) -> u16 {
    for &byte in data {
        crc ^= (byte as u16) << 8;
        for _ in 0..8 {
            crc = if crc & 0x8000 != 0 {
                (crc << 1) ^ 0x1021
            } else {
                crc << 1
            };
        }
    }
    crc
}

pub fn crc16(data: &[u8]) -> u16 {
    crc16_update(CRC_INIT, data)
}

/// CRC the sender is expected to have written for this header + payload.
pub fn expected_crc(header: &Header, payload: &[u8]) -> u16 {
    let crc = crc16_update(CRC_INIT, &header.crc_bytes());
    crc16_update(crc, payload)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_header() -> Header {
        Header {
            flags: 0,
            n_pairs: 4,
            rate_hz: 10_000,
        }
    }

    #[test]
    fn crc16_matches_ccitt_false_check_vector() {
        assert_eq!(crc16(b"123456789"), 0x29B1);
    }

    #[test]
    fn header_round_trips() {
        let header = sample_header();
        let payload = [0u8; 16];
        let crc = expected_crc(&header, &payload);
        let raw = header.encode(crc);

        let (decoded, decoded_crc) = Header::decode(&raw).unwrap();
        assert_eq!(decoded, header);
        assert_eq!(decoded_crc, crc);
        assert_eq!(expected_crc(&decoded, &payload), decoded_crc);
    }

    #[test]
    fn bad_magic_is_rejected() {
        let raw = sample_header().encode(0);
        let mut bad = raw;
        bad[0] = 0;
        assert!(Header::decode(&bad).is_none());
    }

    #[test]
    fn bad_version_is_rejected() {
        let raw = sample_header().encode(0);
        let mut bad = raw;
        bad[2] = VERSION + 1;
        assert!(Header::decode(&bad).is_none());
    }

    #[test]
    fn zero_pairs_or_rate_is_rejected() {
        let raw = Header {
            flags: 0,
            n_pairs: 0,
            rate_hz: 10_000,
        }
        .encode(0);
        assert!(Header::decode(&raw).is_none());

        let raw = Header {
            flags: 0,
            n_pairs: 8,
            rate_hz: 0,
        }
        .encode(0);
        assert!(Header::decode(&raw).is_none());
    }

    #[test]
    fn oversized_payload_is_rejected() {
        let raw = Header {
            flags: 0,
            n_pairs: MAX_PAIRS + 1,
            rate_hz: 10_000,
        }
        .encode(0);
        assert!(Header::decode(&raw).is_none());
    }

    #[test]
    fn payload_crc_changes_when_payload_changes() {
        let header = sample_header();
        let payload = [1u8, 2, 3, 4];
        let crc = expected_crc(&header, &payload);
        assert_ne!(crc, expected_crc(&header, &[1u8, 2, 3, 5]));
    }

    #[test]
    fn crc_detects_every_single_bit_payload_change() {
        let header = sample_header();
        let payload: Vec<u8> = (0..32).map(|index| (index * 37) as u8).collect();
        let expected = expected_crc(&header, &payload);

        for byte_index in 0..payload.len() {
            for bit in 0..8 {
                let mut changed = payload.clone();
                changed[byte_index] ^= 1 << bit;
                assert_ne!(expected, expected_crc(&header, &changed));
            }
        }
    }

    #[test]
    fn crc_detects_single_bit_changes_in_covered_header_fields() {
        let header = sample_header();
        let payload = [0x12, 0x34, 0x56, 0x78];
        let expected = expected_crc(&header, &payload);

        for bit in 0..8 {
            let changed = Header {
                flags: header.flags ^ (1 << bit),
                ..header
            };
            assert_ne!(expected, expected_crc(&changed, &payload));
        }

        for bit in 0..16 {
            let changed = Header {
                n_pairs: header.n_pairs ^ (1 << bit),
                ..header
            };
            assert_ne!(expected, expected_crc(&changed, &payload));
        }

        for bit in 0..32 {
            let changed = Header {
                rate_hz: header.rate_hz ^ (1 << bit),
                ..header
            };
            assert_ne!(expected, expected_crc(&changed, &payload));
        }
    }
}
