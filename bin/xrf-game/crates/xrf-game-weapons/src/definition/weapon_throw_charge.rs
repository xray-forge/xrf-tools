use serde::Serialize;
use xrf_game_definition::Definition;

/// Throw that gains speed while it is held back.
#[derive(Clone, Copy, Debug, Definition, PartialEq, Serialize)]
pub struct WeaponThrowCharge {
  /// Speed of a throw let go at once.
  #[field(min = 0, max = 1000, unit = "metres a second")]
  pub start_speed: f32,
  /// Speed of a throw held for the whole `time`, above `start_speed`.
  #[field(above = 0, max = 1000, unit = "metres a second")]
  pub full_speed: f32,
  /// Time from the moment the weapon is ready until the throw has its full speed.
  #[field(above = 0, unit = "seconds")]
  pub time: f32,
}

impl WeaponThrowCharge {
  /// Returns the speed that a throw of `speed` has after it is held for `delta` seconds more.
  pub(crate) fn gain(&self, speed: f32, delta: f32) -> f32 {
    let gained: f32 = (self.full_speed - self.start_speed) * delta / self.time;

    (speed + gained).min(self.full_speed)
  }

  /// Returns how far a throw of `speed` is charged, from 0 to 1.
  pub fn get_share(&self, speed: f32) -> f32 {
    ((speed - self.start_speed) / (self.full_speed - self.start_speed)).clamp(0.0, 1.0)
  }
}
