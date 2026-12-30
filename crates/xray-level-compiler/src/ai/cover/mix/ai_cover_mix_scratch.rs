/// Buffers reused from one mixed node to the next.
#[derive(Debug, Default)]
pub struct AiCoverMixScratch {
  /// Corners within reach, by index among the mixer's corners.
  pub(crate) nearest: Vec<u32>,
  pub(crate) weights: Vec<AiCoverWeight>,
}

/// Weight of a corner the node walks straight to, before normalisation.
#[derive(Clone, Copy, Debug)]
pub(crate) struct AiCoverWeight {
  /// Index among the mixer's corners.
  pub(crate) corner: u32,
  pub(crate) weight: f32,
}
