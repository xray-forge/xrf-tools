use std::time::Duration;

/// Tick on the scene's clock: its time, the horizon up to which starting sounds get their voice, and the seconds since
/// the last tick.
#[derive(Clone, Copy)]
pub(crate) struct TickTime {
  pub(crate) now: Duration,
  pub(crate) horizon: Duration,
  pub(crate) seconds: f32,
}
