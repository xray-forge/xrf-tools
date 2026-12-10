/// The height fog's scattering's stages, in the order they draw.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum FogScatteringStage {
  /// The scene blurred to a quarter of the frame.
  Quarter,
  /// That blurred to half of it.
  Half,
  /// The scene scattered by the blurs.
  Scattering,
}

impl FogScatteringStage {
  /// What its pass is named by.
  pub(crate) const fn get_label(self) -> &'static str {
    match self {
      Self::Quarter => "fog scatter quarter",
      Self::Half => "fog scatter half",
      Self::Scattering => "fog scattering",
    }
  }
}
