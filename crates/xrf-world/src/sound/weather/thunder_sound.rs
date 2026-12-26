use std::time::{Duration, Instant};

use xrf_math::glam::Vec3;

/// Sound of a thunder strike, `play_no_feedback` in `CEffect_Thunderbolt::Bolt`: the bolt's section, its position in
/// engine space, and its distance from the camera.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ThunderSound {
  pub bolt: String,
  pub position: Vec3,
  pub distance: f32,
  /// Time of the strike on the frame's clock.
  pub at: Instant,
}

impl ThunderSound {
  /// Speed of sound used for the delay, in metres per second, as in the engine.
  pub(crate) const SPEED: f32 = 300.0;

  /// Returns the delay from the strike to its sound, `distance / SPEED`.
  pub(crate) fn get_delay(&self) -> Duration {
    Duration::try_from_secs_f32(self.distance / Self::SPEED).unwrap_or_default()
  }

  /// Returns the audible range in metres, from half to twice the distance.
  pub(crate) fn get_range(&self) -> [f32; 2] {
    [self.distance / 2.0, self.distance * 2.0]
  }
}
