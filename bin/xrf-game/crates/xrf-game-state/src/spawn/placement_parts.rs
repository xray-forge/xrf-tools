use xrf_collections::{HashMap, HashSet};
use xrf_game_movement::LadderPart;
use xrf_game_objects::PlacementKey;
use xrf_game_volumes::VolumePart;

/// Parts of placements that systems outside the object registry read, each kind by placement key.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlacementParts {
  pub volumes: HashMap<PlacementKey, VolumePart>,
  pub ladders: HashMap<PlacementKey, LadderPart>,
  /// Smart terrains, which their own custom data configures.
  pub smart_terrains: HashSet<PlacementKey>,
  /// Hanging lamps to draw. The rest stand only in X-Ray's oldest renderer.
  pub lamps: HashSet<PlacementKey>,
}
