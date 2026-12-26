use xrf_math::glam::Vec3;

/// Wind of the weather's ambient effects (`wind_strength_factor`, `wind_blast_direction`), in engine space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AmbientGust {
  pub strength: f32,
  pub direction: Vec3,
  /// `Wind_Gust` of the extended engine's rain (`CEffect_Rain::Prepare`), a noise between -4/3 and 4/3.
  ///
  /// It varies the wind's velocity before that tilts the drops.
  pub rain: f32,
}

impl AmbientGust {
  /// Returns the velocity of a campfire's idle particles, `wind_blast_direction * wind_strength_factor`
  /// (`CZoneCampfire`).
  pub fn get_velocity(&self) -> Vec3 {
    self.direction * self.strength
  }
}

impl Default for AmbientGust {
  /// Returns still air: a strength of 0.5, since the noise is zero without gusts, along `x` as `CEnvironment` starts
  /// it.
  fn default() -> Self {
    Self {
      strength: 0.5,
      direction: Vec3::X,
      rain: 0.0,
    }
  }
}
