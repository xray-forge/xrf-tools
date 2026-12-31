/// Weight of a corner the node walks straight to, before normalisation.
#[derive(Clone, Copy, Debug)]
pub(crate) struct AiCoverWeight {
  /// Index among the mixer's corners.
  pub(crate) corner: u32,
  pub(crate) weight: f32,
}
