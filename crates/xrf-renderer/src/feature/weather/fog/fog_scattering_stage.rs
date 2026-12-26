/// Stages of the height fog scattering, in drawing order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum FogScatteringStage {
  /// Blurs the scene to a quarter of the frame size.
  Quarter,
  /// Blurs the quarter to half of the frame size.
  Half,
  /// Scatters the scene by the blurs.
  Scattering,
}

impl FogScatteringStage {
  /// Returns the pass name of the stage.
  pub(crate) const fn get_label(self) -> &'static str {
    match self {
      Self::Quarter => "fog scatter quarter",
      Self::Half => "fog scatter half",
      Self::Scattering => "fog scattering",
    }
  }
}
