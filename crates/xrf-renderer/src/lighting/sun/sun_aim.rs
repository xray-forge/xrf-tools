use xrf_math::glam::Vec3;

/// Light a cascade is fitted under. Both directions are where the light travels, normalized.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SunAim {
  /// Direction of the sun this frame.
  pub sun: Vec3,
  /// Direction the cascade's map is drawn for.
  pub light: Vec3,
  /// Least radians the sun may stand from `light` before the map is out of date; its texels may allow more.
  pub held_turn: f32,
}

impl SunAim {
  /// Returns an aim at the sun itself, its map held by its texels alone.
  pub(crate) fn at(sun: Vec3) -> Self {
    Self {
      sun,
      light: sun,
      held_turn: 0.0,
    }
  }
}
