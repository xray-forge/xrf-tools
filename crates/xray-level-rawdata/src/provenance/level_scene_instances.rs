use serde::{Deserialize, Serialize};

use crate::provenance::level_scene_instance_placement::LevelSceneInstancePlacement;
use crate::provenance::level_scene_library_object::LevelSceneLibraryObject;
use crate::provenance::level_scene_tree_match::LevelSceneTreeMatch;

/// Library objects found in the static geometry: the objects copied and their placements.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelSceneInstances {
  pub objects: Vec<LevelSceneLibraryObject>,
  pub placements: Vec<LevelSceneInstancePlacement>,
  /// Tree models replaced by library trees.
  #[serde(default)]
  pub trees: Vec<LevelSceneTreeMatch>,
}
