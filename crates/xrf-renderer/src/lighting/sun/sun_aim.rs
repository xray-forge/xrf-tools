use xrf_math::glam::Vec3;

/// Light a cascade is fitted under. Both directions are where the light travels, normalized.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SunAim {
  /// Direction of the sun this frame.
  pub sun: Vec3,
  /// Direction the cascade's map is drawn for.
  pub light: Vec3,
}

impl SunAim {
  /// Returns an aim at the sun itself.
  pub(crate) fn at(sun: Vec3) -> Self {
    Self { sun, light: sun }
  }
}
