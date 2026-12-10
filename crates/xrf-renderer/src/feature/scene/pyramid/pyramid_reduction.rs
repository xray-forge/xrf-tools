/// Which depth a depth pyramid's texel keeps of the four below it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum PyramidReduction {
  /// The farthest, which an occlusion cull tests against.
  Farthest,
  /// The nearest, which the reflections' rays step over.
  Nearest,
}

impl PyramidReduction {
  /// Each reduction, in the order its pipelines are listed.
  pub(crate) const ALL: [Self; 2] = [Self::Farthest, Self::Nearest];

  /// Where its pipelines stand in a list of each reduction's.
  pub(crate) fn get_index(self) -> usize {
    match self {
      Self::Farthest => 0,
      Self::Nearest => 1,
    }
  }
}
