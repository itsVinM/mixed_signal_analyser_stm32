use crate::frame::BYTES_PER_PAIR;

pub const ADC_VREF_MV: u32 = 3_300;
pub const ADC_FULL_SCALE: u32 = 4_095;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SamplePair {
    pub channel0: u16,
    pub channel1: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PwmMetrics {
    pub measured_frequency_hz: u32,
    pub frequency_error_ppm: i32,
    pub duty_basis_points: u32,
    pub nearest_nominal_duty_percent: u8,
    pub duty_error_basis_points: i32,
}

pub fn counts_to_mv(counts: u16) -> u32 {
    counts as u32 * ADC_VREF_MV / ADC_FULL_SCALE
}

pub fn pwm_metrics(
    period_ticks: u32,
    width_ticks: u32,
    timer_tick_hz: u32,
    expected_frequency_hz: u32,
    nominal_duties_percent: &[u8],
) -> Option<PwmMetrics> {
    if period_ticks == 0
        || width_ticks > period_ticks
        || timer_tick_hz == 0
        || expected_frequency_hz == 0
        || nominal_duties_percent.is_empty()
        || nominal_duties_percent.iter().any(|duty| *duty > 100)
    {
        return None;
    }

    let target_ticks = u64::from(expected_frequency_hz) * u64::from(period_ticks);
    let target_ticks_i64 = i64::try_from(target_ticks).ok()?;
    let tick_error = i64::from(timer_tick_hz) - target_ticks_i64;
    let scaled_error = tick_error.checked_mul(1_000_000)?;
    let rounded_error = if scaled_error < 0 {
        -((-scaled_error + target_ticks_i64 / 2) / target_ticks_i64)
    } else {
        (scaled_error + target_ticks_i64 / 2) / target_ticks_i64
    };

    let measured_frequency_hz =
        (u64::from(timer_tick_hz) + u64::from(period_ticks) / 2) / u64::from(period_ticks);
    let duty_basis_points =
        (u64::from(width_ticks) * 10_000 + u64::from(period_ticks) / 2) / u64::from(period_ticks);
    let duty_basis_points = u32::try_from(duty_basis_points).ok()?;

    let (nearest_nominal_duty_percent, duty_error_basis_points) = nominal_duties_percent
        .iter()
        .copied()
        .map(|nominal| {
            let error = duty_basis_points as i32 - i32::from(nominal) * 100;
            (nominal, error)
        })
        .min_by_key(|(_, error)| error.abs())?;

    Some(PwmMetrics {
        measured_frequency_hz: u32::try_from(measured_frequency_hz).ok()?,
        frequency_error_ppm: i32::try_from(rounded_error).ok()?,
        duty_basis_points,
        nearest_nominal_duty_percent,
        duty_error_basis_points,
    })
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

    #[test]
    fn pwm_metrics_reports_frequency_and_nearest_duty_error() {
        let metrics = pwm_metrics(101, 27, 1_000_000, 10_000, &[10, 25, 50, 75]).unwrap();

        assert_eq!(metrics.measured_frequency_hz, 9_901);
        assert_eq!(metrics.frequency_error_ppm, -9_901);
        assert_eq!(metrics.duty_basis_points, 2_673);
        assert_eq!(metrics.nearest_nominal_duty_percent, 25);
        assert_eq!(metrics.duty_error_basis_points, 173);
    }

    #[test]
    fn pwm_metrics_rejects_invalid_capture_parameters() {
        assert_eq!(pwm_metrics(0, 0, 1_000_000, 10_000, &[25]), None);
        assert_eq!(pwm_metrics(100, 101, 1_000_000, 10_000, &[25]), None);
        assert_eq!(pwm_metrics(100, 25, 0, 10_000, &[25]), None);
        assert_eq!(pwm_metrics(100, 25, 1_000_000, 0, &[25]), None);
        assert_eq!(pwm_metrics(100, 25, 1_000_000, 10_000, &[]), None);
        assert_eq!(pwm_metrics(100, 25, 1_000_000, 10_000, &[101]), None);
    }
}
