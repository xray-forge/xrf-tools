use serde::Serialize;
use xray_spawn::AnySpawnFile;

use crate::info::game_spawn_report::GameSpawnReport;
use crate::info::spawn_level_report::SpawnLevelReport;

/// Report of `xray-spawn info`, tagged by the `kind` of spawn file.
#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub(crate) enum SpawnInfoReport {
  Game(GameSpawnReport),
  Level(SpawnLevelReport),
}

impl SpawnInfoReport {
  pub(crate) fn new(file: &AnySpawnFile) -> Self {
    match file {
      AnySpawnFile::Game(file) => Self::Game(GameSpawnReport::new(file)),
      AnySpawnFile::Level(file) => Self::Level(SpawnLevelReport::new(file)),
    }
  }
}
