use std::f32::consts::TAU;

use xrf_math::glam::Vec3;
use xrf_renderer_contract::RenderFoliageSway;

/// Swing of the grass in the ambient wind, as `CDetailManager::hw_Render` blends it.
pub(crate) struct GrassSwing;

impl GrassSwing {
  /// Waves of the two winds through the level, in renderer space.
  const WAVES: [Vec3; 2] = [
    Vec3::new(1.0 / 5.0 / TAU, 1.0 / 7.0 / TAU, -1.0 / 3.0 / TAU),
    Vec3::new(1.0 / 3.0 / TAU, 1.0 / 7.0 / TAU, -1.0 / 5.0 / TAU),
  ];

  /// Returns the sways of the grass's two winds at a `strength` of the ambient wind: the normal swing of `[details]` in
  /// `system.ltx` at 0, its fast one at 1.
  pub(crate) fn get_sways(strength: f32) -> [RenderFoliageSway; 2] {
    let normal: [RenderFoliageSway; 2] = [Self::sway(0, 0.1, 30.0, 2.0), Self::sway(1, 0.05, 1.0, 2.0)];
    let fast: [RenderFoliageSway; 2] = [Self::sway(0, 0.35, 5.0, 0.5), Self::sway(1, 0.2, 0.5, 0.5)];

    [0, 1].map(|wind| normal[wind].lerp(fast[wind], strength))
  }

  /// Returns the sway of one `wind` by its `swing_*_amp`, `swing_*_rot` and `swing_*_speed`.
  fn sway(wind: usize, amplitude: f32, turn_period: f32, speed: f32) -> RenderFoliageSway {
    RenderFoliageSway {
      amplitude,
      turn_period,
      wave_vector: Self::WAVES[wind],
      wave_frequency: speed / TAU,
    }
  }
}
