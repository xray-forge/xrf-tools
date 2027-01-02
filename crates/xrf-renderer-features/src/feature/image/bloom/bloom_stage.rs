/// Stages of the separable bloom, in drawing order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum BloomStage {
  /// Builds the bloom from the high target.
  Prefilter,
  /// Blurs it across.
  BlurHorizontal,
  /// Blurs it down.
  BlurVertical,
}

impl BloomStage {
  pub(crate) const ALL: [Self; 3] = [Self::Prefilter, Self::BlurHorizontal, Self::BlurVertical];

  /// Returns the stage's index, which is also its pipeline's.
  pub(crate) const fn get_index(self) -> usize {
    self as usize
  }

  /// Returns the stage's pass name in the frame graph.
  pub(crate) const fn get_name(self) -> &'static str {
    match self {
      Self::Prefilter => "bloom prefilter",
      Self::BlurHorizontal => "bloom blur horizontal",
      Self::BlurVertical => "bloom blur vertical",
    }
  }
}
