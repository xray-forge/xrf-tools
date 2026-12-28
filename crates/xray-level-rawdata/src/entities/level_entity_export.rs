use xray_spawn::LevelSpawnFile;

/// Spawn lists of a scene's entities, each `None` when empty, which the Build does not write.
#[derive(Clone, Debug, PartialEq)]
pub struct LevelEntityExport {
  pub spawn: Option<LevelSpawnFile>,
  pub respawn: Option<LevelSpawnFile>,
}
