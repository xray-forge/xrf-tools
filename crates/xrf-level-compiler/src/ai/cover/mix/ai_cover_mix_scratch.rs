/// What mixing a node fills and empties, kept from one node to the next.
#[derive(Debug, Default)]
pub struct AiCoverMixScratch {
  /// The corners within reach, by their place among the mixer's.
  pub(crate) nearest: Vec<u32>,
  pub(crate) weights: Vec<AiCoverWeight>,
}

/// How much a corner the node walks straight to counts, before the weights are shared out.
#[derive(Clone, Copy, Debug)]
pub(crate) struct AiCoverWeight {
  /// Its place among the mixer's corners.
  pub(crate) corner: u32,
  pub(crate) weight: f32,
}
