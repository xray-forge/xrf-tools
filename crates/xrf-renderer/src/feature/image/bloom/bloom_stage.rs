/// The engine's bloom's three stages, in the order they draw.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum BloomStage {
  /// Built from the high target.
  Prefilter,
  /// Blurred across.
  BlurHorizontal,
  /// Blurred down.
  BlurVertical,
}

impl BloomStage {
  pub(crate) const ALL: [Self; 3] = [Self::Prefilter, Self::BlurHorizontal, Self::BlurVertical];

  /// Its place among the stages, which its pipeline is kept at.
  pub(crate) const fn get_index(self) -> usize {
    self as usize
  }

  /// The stage's pass, as the frame graph names it.
  pub(crate) const fn get_name(self) -> &'static str {
    match self {
      Self::Prefilter => "bloom prefilter",
      Self::BlurHorizontal => "bloom blur horizontal",
      Self::BlurVertical => "bloom blur vertical",
    }
  }
}
