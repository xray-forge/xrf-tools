/// The mip-chain bloom's stages, by the pipeline each draws with.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum MipChainBloomStage {
  /// A blur of the frame at half its size, across or down.
  Blur,
  /// The bloom built from the blurred frame.
  Prefilter,
  /// A halving of the bloom.
  Downsample,
  /// A doubling of the bloom, adding the halving of its size.
  Upsample,
  /// The bloom finished at half the frame's size.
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

  /// Its place among the stages, which its pipeline is kept at.
  pub(crate) const fn get_index(self) -> usize {
    self as usize
  }
}
