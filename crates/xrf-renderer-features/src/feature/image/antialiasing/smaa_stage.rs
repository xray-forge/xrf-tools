/// Stages of SMAA, in drawing order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum SmaaStage {
  /// Finds the edges in the frame.
  Edges,
  /// Computes the blend weights along the edges.
  Weights,
  /// Blends the frame by the weights.
  Blend,
}

impl SmaaStage {
  pub(crate) const ALL: [Self; 3] = [Self::Edges, Self::Weights, Self::Blend];
  pub(crate) const COUNT: usize = Self::ALL.len();

  /// Returns the stage's index, which is also its pipeline's.
  pub(crate) const fn get_index(self) -> usize {
    self as usize
  }

  /// Returns the stage's pass name in the frame graph.
  pub(crate) const fn get_name(self) -> &'static str {
    match self {
      Self::Edges => "smaa edges",
      Self::Weights => "smaa weights",
      Self::Blend => "smaa",
    }
  }
}
