use xrf_math::glam::Vec3;

/// Sway of trees or grass: a lean whose direction turns around the compass, carried through the level by a wave.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RenderFoliageSway {
  /// Farthest lean, in metres for each metre of a plant's height.
  pub amplitude: f32,
  /// Seconds the lean takes to turn once around the compass, or 0 for one that keeps its direction.
  pub turn_period: f32,
  /// Waves in a metre along each axis of renderer space. The wave runs against this vector.
  pub wave_vector: Vec3,
  /// Waves that pass a plant in a second.
  pub wave_frequency: f32,
}

impl RenderFoliageSway {
  /// Returns the sway between this one and `to`, by the share `t`.
  pub fn lerp(self, to: Self, t: f32) -> Self {
    let lerp = |from: f32, to: f32| from + (to - from) * t;

    Self {
      amplitude: lerp(self.amplitude, to.amplitude),
      turn_period: lerp(self.turn_period, to.turn_period),
      wave_vector: self.wave_vector.lerp(to.wave_vector, t),
      wave_frequency: lerp(self.wave_frequency, to.wave_frequency),
    }
  }
}
