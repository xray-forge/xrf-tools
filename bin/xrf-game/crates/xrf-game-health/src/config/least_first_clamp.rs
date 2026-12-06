/// Holds `value` between `low` and `high` as X-Ray's `clamp` does, the least tested first, so a `low` above `high`
/// wins where `f32::clamp` would panic.
pub(crate) fn clamp_least_first(value: f32, (low, high): (f32, f32)) -> f32 {
  if value < low {
    low
  } else if value > high {
    high
  } else {
    value
  }
}
