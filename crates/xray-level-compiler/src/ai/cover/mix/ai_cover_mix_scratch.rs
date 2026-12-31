use crate::ai::cover::mix::ai_cover_weight::AiCoverWeight;

/// Buffers reused from one mixed node to the next.
#[derive(Debug, Default)]
pub struct AiCoverMixScratch {
  /// Corners within reach, by index among the mixer's corners.
  pub(crate) nearest: Vec<u32>,
  pub(crate) weights: Vec<AiCoverWeight>,
}
