use std::time::Duration;

use xrf_math::glam::Vec3;

/// Light of a shot or an explosion, which fades out by the loop's time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GameFadingLight {
  /// Loop's time of the tick that lit it.
  pub(crate) lit: Duration,
  pub(crate) color: Vec3,
  pub(crate) range: f32,
  /// Time it takes to fade, in seconds.
  pub(crate) time: f32,
}

impl GameFadingLight {
  /// Returns the share of the light left at the loop's time `now`, or `None` once it has faded.
  pub(crate) fn get_share(&self, now: Duration) -> Option<f32> {
    let share: f32 = 1.0 - now.saturating_sub(self.lit).as_secs_f32() / self.time;

    (self.time > 0.0 && share > 0.0).then_some(share)
  }
}
