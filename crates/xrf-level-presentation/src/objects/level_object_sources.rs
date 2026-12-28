use xray_level::LevelDynamicLight;
use xray_spawn::SpawnLevelGraph;
use xrf_level_source::{LevelPlacements, LevelSpawn};

/// Sources of a level's objects: its spawn, graph, companion files and static lights.
///
/// All but the spawn may be absent, as when unreadable.
#[derive(Clone, Copy)]
pub struct LevelObjectSources<'a> {
  pub spawn: &'a LevelSpawn,
  pub graph: Option<&'a SpawnLevelGraph>,
  pub placements: Option<&'a LevelPlacements>,
  pub lights: &'a [LevelDynamicLight],
}

impl<'a> LevelObjectSources<'a> {
  /// Creates sources with the spawn's objects only.
  pub fn of_spawn(spawn: &'a LevelSpawn) -> Self {
    Self {
      spawn,
      graph: None,
      placements: None,
      lights: &[],
    }
  }
}
