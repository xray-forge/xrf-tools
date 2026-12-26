/// Stages of the mip-chain bloom, one per pipeline.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum MipChainBloomStage {
  /// Blurs the frame at half its size, across or down.
  Blur,
  /// Builds the bloom from the blurred frame.
  Prefilter,
  /// Halves the bloom.
  Downsample,
  /// Doubles the bloom and adds the halving of its size.
  Upsample,
  /// Finishes the bloom at half the frame's size.
  Finish,
}

impl MipChainBloomStage {
  pub(crate) const ALL: [Self; 5] = [
    Self::Blur,
    Self::Prefilter,
    Self::Downsample,
    Self::Upsample,
    Self::Finish,
  ];
  pub(crate) const COUNT: usize = Self::ALL.len();

  /// Returns the stage's index, which is also its pipeline's.
  pub(crate) const fn get_index(self) -> usize {
    self as usize
  }
}
