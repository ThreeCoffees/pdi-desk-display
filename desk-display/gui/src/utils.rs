const ROUNDING_HALF: f32 = 0.5;

pub(crate) fn round_to_u32(value: f32) -> u32 {
    if value.is_finite() && value > 0.0 {
        (value + ROUNDING_HALF) as u32
    } else {
        0
    }
}

pub(crate) fn to_i32(value: u32) -> i32 {
    i32::try_from(value).unwrap_or(i32::MAX)
}
