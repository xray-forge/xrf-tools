use std::time::Instant;

use xrf_math::glam::Vec3;

/// A shot's flash as `CShootingObject::Light_Start` lights it: its colour and range as drawn for the shot, fading to
/// nothing over its time (`Light_Render`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GameShotLight {
  pub lit: Instant,
  pub color: Vec3,
  pub range: f32,
  /// Seconds it fades over (`light_time`).
  pub time: f32,
}

impl GameShotLight {
  /// The engine's least range of a flash, however far it has faded.
  const LEAST_RANGE: f32 = 0.1;

  /// Its colour and range at `now`, both scaled by the share of its time left, the range no less than a tenth of a
  /// metre; none once its time is up.
  pub(crate) fn get_at(&self, now: Instant) -> Option<(Vec3, f32)> {
    let scale: f32 = 1.0 - now.saturating_duration_since(self.lit).as_secs_f32() / self.time;

    (self.time > 0.0 && scale > 0.0).then(|| (self.color * scale, (self.range * scale).max(Self::LEAST_RANGE)))
  }
}
