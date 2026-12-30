use serde::Serialize;
use xray_spawn::LevelSpawnFile;

use crate::info::spawn_level_section_report::SpawnLevelSectionReport;

/// Report of `xray-spawn info` for a level's spawn list, with its objects counted by section.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SpawnLevelReport {
  sections: Vec<SpawnLevelSectionReport>,
}

impl SpawnLevelReport {
  pub(crate) fn new(file: &LevelSpawnFile) -> Self {
    Self {
      sections: SpawnLevelSectionReport::list(file),
    }
  }
}
