//! Property tests for the wire contract, compiled on the host only.
//!
//! These complement the fixed unit tests in `protocol.rs`: they explore the
//! whole input space of CRC-8/ATM and the streaming parser instead of a handful
//! of hand-picked vectors.

#![cfg(not(target_os = "none"))]

use proptest::prelude::*;
use crate::protocol::{crc8, encode, Decoded, FrameParser, MAX_FRAME, MAX_PAYLOAD};

proptest! {
    /// Appending the CRC of a message makes the CRC of the extended message
    /// zero. This is the remainder property CRC-8/ATM (poly 0x07, init 0,
    /// no reflection, no xorout) must satisfy.
    #[test]
    fn crc8_appended_remainder_is_zero(data in prop::collection::vec(any::<u8>(), 0..=64)) {
        let mut extended = data.clone();
        extended.push(crc8(&data));
        prop_assert_eq!(crc8(&extended), 0);
    }

    /// Every single-bit error within the largest frame is detected. A degree-8
    /// CRC guarantees this for bursts up to 8 bits, and a fortiori for one bit.
    #[test]
    fn crc8_detects_single_bit_flips(
        data in prop::collection::vec(any::<u8>(), 1..=MAX_PAYLOAD),
        index in 0usize..MAX_PAYLOAD,
        bit in 0u8..8,
    ) {
        let index = index % data.len();
        let mut corrupted = data.clone();
        corrupted[index] ^= 1 << bit;
        prop_assert_ne!(crc8(&data), crc8(&corrupted));
    }

    /// The parser is bounded for every possible byte stream: no matter how much
    /// garbage arrives, it never buffers more than one maximum-size frame and
    /// never reports a payload longer than the wire format allows.
    #[test]
    fn parser_never_frames_badly(stream in prop::collection::vec(any::<u8>(), 0..=512)) {
        let mut parser = FrameParser::new();
        for byte in stream {
            if let Some(decoded) = parser.push(byte) {
                if let Decoded::Frame { len, .. } = decoded {
                    prop_assert!(len <= MAX_PAYLOAD, "emitted len={len}");
                }
            }
            prop_assert!(parser.buffered() <= MAX_FRAME, "buffer overflowed");
        }
    }

    /// Any valid frame surrounded by arbitrary garbage is still decoded. The
    /// `SYNC + oversized len + junk` triples flush any partial frame the prefix
    /// may have started; more than MAX_FRAME triples guarantees at least one
    /// complete triple is seen from a clean buffer boundary.
    #[test]
    fn parser_recovers_frame_after_garbage(
        garbage in prop::collection::vec(any::<u8>(), 0..=64),
        kind in any::<u8>(),
        payload in prop::collection::vec(any::<u8>(), 0..=MAX_PAYLOAD),
    ) {
        let (frame, n) = encode(kind, &payload);
        let mut stream = garbage;
        for _ in 0..MAX_FRAME {
            stream.extend_from_slice(&[0x7E, 0xFF, 0xFF]);
        }
        stream.extend_from_slice(&frame[..n]);

        let mut parser = FrameParser::new();
        let mut found = false;
        for byte in stream {
            if let Some(Decoded::Frame { kind: got, payload: got_payload, len }) = parser.push(byte) {
                if got == kind && len == payload.len() && &got_payload[..len] == &payload[..] {
                    found = true;
                }
            }
        }
        prop_assert!(found, "valid frame was lost in garbage");
    }
}
