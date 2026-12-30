use serde::Serialize;
use xray_spawn::LevelSpawnFile;

/// One config section and the number of objects a level spawns from it.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SpawnLevelSectionReport {
  name: String,
  objects: usize,
}

impl SpawnLevelSectionReport {
  /// Lists every section the spawn list uses, by name.
  pub(crate) fn list(file: &LevelSpawnFile) -> Vec<Self> {
    file
      .count_sections()
      .into_iter()
      .map(|(name, objects)| Self {
        name: name.to_owned(),
        objects,
      })
      .collect()
  }
}
