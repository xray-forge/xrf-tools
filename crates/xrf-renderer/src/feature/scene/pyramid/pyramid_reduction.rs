/// Depth a pyramid's texel keeps of the four below it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum PyramidReduction {
  /// Farthest depth, for occlusion culling.
  Farthest,
  /// Nearest depth, for the reflections' rays.
  Nearest,
}

impl PyramidReduction {
  /// Every reduction, in the order of its pipelines.
  pub(crate) const ALL: [Self; 2] = [Self::Farthest, Self::Nearest];

  /// Returns the index of its pipelines in a list by reduction.
  pub(crate) fn get_index(self) -> usize {
    match self {
      Self::Farthest => 0,
      Self::Nearest => 1,
    }
  }
}
