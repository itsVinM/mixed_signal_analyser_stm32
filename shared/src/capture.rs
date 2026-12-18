use crate::frame::BYTES_PER_PAIR;

pub const ADC_VREF_MV: u32 = 3_300;
pub const ADC_FULL_SCALE: u32 = 4_095;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SamplePair {
    pub channel0: u16,
    pub channel1: u16,
}

pub fn counts_to_mv(counts: u16) -> u32 {
    counts as u32 * ADC_VREF_MV / ADC_FULL_SCALE
}

pub fn decode_pair(payload: &[u8], index: usize) -> Option<SamplePair> {
    let start = index.checked_mul(BYTES_PER_PAIR)?;
    let end = start.checked_add(BYTES_PER_PAIR)?;
    let pair = payload.get(start..end)?;

    Some(SamplePair {
        channel0: u16::from_le_bytes([pair[0], pair[1]]),
        channel1: u16::from_le_bytes([pair[2], pair[3]]),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_to_mv_covers_the_rails_and_midpoint() {
        assert_eq!(counts_to_mv(0), 0);
        assert_eq!(counts_to_mv(2_048), 1_650);
        assert_eq!(counts_to_mv(ADC_FULL_SCALE as u16), ADC_VREF_MV);
    }

    #[test]
    fn decode_pair_preserves_channel_order_and_little_endian_values() {
        let payload = [0x34, 0x12, 0xCD, 0xAB, 0x02, 0x01, 0x04, 0x03];

        assert_eq!(
            decode_pair(&payload, 0),
            Some(SamplePair {
                channel0: 0x1234,
                channel1: 0xABCD,
            })
        );
        assert_eq!(
            decode_pair(&payload, 1),
            Some(SamplePair {
                channel0: 0x0102,
                channel1: 0x0304,
            })
        );
    }

    #[test]
    fn decode_pair_rejects_truncated_or_out_of_range_payloads() {
        assert_eq!(decode_pair(&[1, 2, 3], 0), None);
        assert_eq!(decode_pair(&[1, 2, 3, 4], 1), None);
        assert_eq!(decode_pair(&[], usize::MAX), None);
    }
}
