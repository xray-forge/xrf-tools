/// Scale per cd/m² at which a view's light is written, so that half floats hold any scene, and the last frame's scale,
/// by which kept histories are converted.
///
/// Under physical light it is the exposure last read back from the GPU; under the engine's light it is one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PreExposure {
  pub current: f32,
  pub previous: f32,
}

impl PreExposure {
  /// Unscaled light, as the engine's always is.
  pub(crate) const NONE: Self = Self {
    current: 1.0,
    previous: 1.0,
  };

  /// Returns the factor that brings a history of the last frame to this frame's scale, the shaders' `history_scale`;
  /// one when either scale is unknown.
  pub(crate) fn get_history_scale(&self) -> f32 {
    let scale: f32 = self.current / self.previous;

    if scale.is_finite() && scale > 0.0 { scale } else { 1.0 }
  }
}

impl Default for PreExposure {
  fn default() -> Self {
    Self::NONE
  }
}
