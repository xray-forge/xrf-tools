use std::time::Duration;

use crate::host::sound::world_sound::WorldSound;
use crate::host::world_wind_blast::WorldWindBlast;

/// Ambient effect played near the camera, `CEnvAmbient::SEffect`: a particle system and the wind it brings.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WorldAmbientEffect {
  /// Effect or group in `particles.xr`.
  pub particles: String,
  /// Play time before the effect is stopped, `life_time`.
  pub life_time: Duration,
  /// Offset from the camera, in engine space.
  pub offset: [f32; 3],
  /// Frequency of the wind noise while the effect plays, `wind_gust_factor`.
  pub wind_gust_factor: f32,
  pub wind_blast: WorldWindBlast,
  /// Sound played once at the effect's start, if any.
  pub sound: Option<WorldSound>,
}
