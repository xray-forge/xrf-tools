use std::time::Duration;

use xrf_math::glam::Vec3;

/// Flash of a shot (`CShootingObject::Light_Start`), which fades out by the loop's time (`Light_Render`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GameShotLight {
  /// Loop's time of the tick that fired the shot.
  pub(crate) lit: Duration,
  pub(crate) color: Vec3,
  pub(crate) range: f32,
  /// Time it takes to fade, in seconds (`light_time`).
  pub(crate) time: f32,
}

impl GameShotLight {
  /// Smallest range of a flash in metres, however far it has faded.
  const LEAST_RANGE: f32 = 0.1;

  /// Returns the colour and range at the loop's time `now`, scaled by the share of time left, or `None` once faded.
  ///
  /// The range is at least `LEAST_RANGE`.
  pub(crate) fn get_at(&self, now: Duration) -> Option<(Vec3, f32)> {
    let scale: f32 = 1.0 - now.saturating_sub(self.lit).as_secs_f32() / self.time;

    (self.time > 0.0 && scale > 0.0).then(|| (self.color * scale, (self.range * scale).max(Self::LEAST_RANGE)))
  }
}
