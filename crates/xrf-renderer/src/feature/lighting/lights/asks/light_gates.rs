use xrf_collections::HashMap;
use xrf_visual::LightGroupId;

/// World state that limits a level's lights this frame: the share of each group, and whether the lights of
/// detector-hidden artefacts are lit.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LightGates<'a> {
  /// Visible share of each light group; a missing group shows whole.
  pub shares: &'a HashMap<LightGroupId, f32>,
  pub is_detector_hidden_lit: bool,
}
