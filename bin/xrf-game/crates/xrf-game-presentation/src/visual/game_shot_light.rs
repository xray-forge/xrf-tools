use std::time::Duration;

use xrf_math::glam::Vec3;

/// A shot's flash as `CShootingObject::Light_Start` lights it: its colour and range as drawn for the shot, fading to
/// nothing over its time (`Light_Render`) by the loop's own time, so a held loop holds it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GameShotLight {
  /// The loop's time of the tick that fired it.
  pub(crate) lit: Duration,
  pub(crate) color: Vec3,
  pub(crate) range: f32,
  /// Seconds it fades over (`light_time`).
  pub(crate) time: f32,
}

impl GameShotLight {
  /// The engine's least range of a flash, however far it has faded.
  const LEAST_RANGE: f32 = 0.1;

  /// Its colour and range at the loop's time `now`, both scaled by the share of its time left, the range no less than
  /// a tenth of a metre; none once its time is up.
  pub(crate) fn get_at(&self, now: Duration) -> Option<(Vec3, f32)> {
    let scale: f32 = 1.0 - now.saturating_sub(self.lit).as_secs_f32() / self.time;

    (self.time > 0.0 && scale > 0.0).then(|| (self.color * scale, (self.range * scale).max(Self::LEAST_RANGE)))
  }
}
