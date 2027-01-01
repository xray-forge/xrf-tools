use xrf_collections::HashMap;
use xrf_visual::LightAnimatorDescription;

use crate::host::weather::world_thunderbolt::WorldThunderbolt;
use crate::host::weather::world_thunderbolt_settings::WorldThunderboltSettings;

/// Thunderbolts of a level's weather (`CEffect_Thunderbolt`), from which the world picks each strike.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WorldThunderbolts {
  /// Strike settings, or `None` when the game has none, in which case nothing strikes.
  pub settings: Option<WorldThunderboltSettings>,
  /// Names of each collection's bolts, in file order, by collection name.
  pub collections: HashMap<String, Vec<String>>,
  /// Bolts that a collection names and the game has, by name.
  pub bolts: HashMap<String, WorldThunderbolt>,
  pub animators: Vec<LightAnimatorDescription>,
}
