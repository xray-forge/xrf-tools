/// Limits `value` to the range from `low` to `high` as X-Ray's `clamp`. It tests `low` first, so a `low` above `high`
/// wins where `f32::clamp` would panic.
pub(crate) fn clamp_least_first(value: f32, low: f32, high: f32) -> f32 {
  if value < low {
    low
  } else if value > high {
    high
  } else {
    value
  }
}
