use uuid::Uuid;
use xray_spawn::GraphCrossTableCell;
use xrf_math::Vector3d;

use crate::graph::spawn_graph_point::SpawnGraphPoint;
use crate::graph::spawn_level_game_graph::SpawnLevelGameGraph;
use crate::map::spawn_ai_map::SpawnAiMap;

/// Input of the game graph merge for one level.
#[derive(Clone)]
pub struct SpawnMergeLevel<'a> {
  /// Section of the level in `game_levels.ltx`, `level<id>` in vanilla.
  pub section: String,
  pub name: String,
  /// Name used for the level in a graph point's connection, `caption`.
  pub caption: String,
  pub id: u8,
  /// Offset of the level in the shared world.
  pub offset: Vector3d<f32>,
  pub map: &'a SpawnAiMap,
  pub points: &'a [SpawnGraphPoint],
  pub graph: &'a SpawnLevelGameGraph,
  pub cells: &'a [GraphCrossTableCell],
}

impl SpawnMergeLevel<'_> {
  /// Returns the level's GUID from its `level.ai`.
  pub fn get_guid(&self) -> Uuid {
    self.map.get_header().guid
  }
}
