// HACK: We round to the nearest Very Small Decimal
// to reduce writing out floating point accumulation
// errors to files (mostly relevant for xml formats)
const ROUNDING: usize = 65_536; // 2 ^ 16

pub fn round_float_decimal(value: f32) -> f32 {
    let place = ROUNDING as f32;

    // Round only the fractional part, we do not want to
    // lose any float precision in case a user for some
    // reason has very very large float numbers in files
    let whole = value.trunc();
    let fract = (value.fract() * place).round() / place;

    whole + fract
}

/**
    Converts an optional Luau number into a 16-bit integer component,
    the way Roblox constructors do it: a fraction is truncated,
    and a value outside of the 16-bit range is an error.
*/
pub fn int16_from(value: Option<f64>) -> mlua::Result<i32> {
    let value = value.unwrap_or_default().trunc();
    if value.is_finite() && value >= f64::from(i16::MIN) && value <= f64::from(i16::MAX) {
        Ok(value as i32)
    } else {
        Err(mlua::Error::RuntimeError(format!(
            "number {value} is out of range for a 16-bit integer"
        )))
    }
}

/**
    Validates the keypoint times given to a sequence constructor, the way
    Roblox constructors do it: there must be between 2 and 20 keypoints,
    ordered by time, with the first at time 0 and the last at time 1.

    The first and last times may be off from 0 and 1 by a tiny amount, since
    Roblox also allows that, and it is easy to get from float arithmetic.
*/
pub fn validate_sequence_times(kind: &str, times: &[f32]) -> mlua::Result<()> {
    const MAX_KEYPOINTS: usize = 20;
    const END_TOLERANCE: f32 = 1e-4;

    let error = |message: String| Err(mlua::Error::RuntimeError(message));
    if times.len() > MAX_KEYPOINTS {
        error(format!("{kind}.new(): table is too long."))
    } else if times.len() < 2 {
        error(format!("{kind}: requires at least 2 keypoints"))
    } else if times.windows(2).any(|pair| pair[1] < pair[0]) {
        error(format!("{kind}: all keypoints must be ordered by time"))
    } else if times[0].abs() > END_TOLERANCE {
        error(format!("{kind} must start at time=0.0"))
    } else if (times[times.len() - 1] - 1.0).abs() > END_TOLERANCE {
        error(format!("{kind} must end at time=1.0"))
    } else {
        Ok(())
    }
}
