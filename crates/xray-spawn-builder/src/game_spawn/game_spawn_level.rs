use xray_level::LevelGameFile;
use xray_spawn::AlifeObject;

use crate::graph::spawn_removed_graph_point::SpawnRemovedGraphPoint;
use crate::merge::spawn_merge_level::SpawnMergeLevel;

/// Input of the game spawn build for one level.
pub struct GameSpawnLevel<'a> {
  pub merge: SpawnMergeLevel<'a>,
  /// Objects of `level.spawn` in order, typed by their sections' classes.
  pub objects: &'a [AlifeObject],
  pub game: Option<&'a LevelGameFile>,
  pub removed: &'a [SpawnRemovedGraphPoint],
}
