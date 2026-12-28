use serde::Serialize;
use xray_spawn::LevelSpawnFile;
use xrf_collections::BTreeMap;

/// One config section of a level's spawn list, with its number of objects.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveLevelSpawnSection {
  /// Name of the LTX section the objects are created from.
  pub name: String,
  pub objects: usize,
}

impl ArchiveLevelSpawnSection {
  /// Counts the objects of a level by section, most objects first.
  pub fn of_all(file: &LevelSpawnFile) -> Vec<Self> {
    let counted: BTreeMap<&str, usize> = file.count_sections();
    let mut sections: Vec<Self> = counted
      .into_iter()
      .map(|(name, objects)| Self {
        name: name.to_owned(),
        objects,
      })
      .collect();

    sections.sort_by(|a, b| b.objects.cmp(&a.objects).then_with(|| a.name.cmp(&b.name)));

    sections
  }
}
