use xray_spawn::SpawnId;
use xrf_collections::{HashMap, HashSet};

/// World state that limits a level's lights this frame: campfire shares, slow zones, and whether the lights of
/// detector-hidden artefacts are lit.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LightGates<'a> {
  /// Shown share of each campfire's idle light, by its spawn id; a missing campfire shows whole.
  pub campfire_shares: &'a HashMap<SpawnId, f32>,
  /// Spawn ids of the zones running slow; a torrid one's idle light is out meanwhile.
  pub slow_zones: &'a HashSet<SpawnId>,
  pub is_detector_hidden_lit: bool,
}
