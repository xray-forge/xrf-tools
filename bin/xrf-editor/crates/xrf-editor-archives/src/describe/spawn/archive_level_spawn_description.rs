use serde::Serialize;
use xray_spawn::LevelSpawnFile;

use crate::describe::description::ArchiveBounds;
use crate::describe::source::ArchiveEntryReader;
use crate::describe::spawn::archive_level_spawn_section::ArchiveLevelSpawnSection;

/// Description of a level's spawn list.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveLevelSpawnDescription {
  pub objects: usize,
  /// Spawned objects, grouped by config section.
  pub sections: Vec<ArchiveLevelSpawnSection>,
  /// Extent of the object positions, absent for an empty list.
  pub bounds: Option<ArchiveBounds>,
  pub size: u64,
}

impl ArchiveLevelSpawnDescription {
  /// Reads the spawn list of an opened entry, or returns `None` for another kind of `.spawn`.
  ///
  /// It reads every object, so check the entry against the size limit first.
  pub fn of_entry(entry: &mut ArchiveEntryReader) -> Option<Self> {
    let file: LevelSpawnFile = entry.read_container::<LevelSpawnFile>().ok()?;

    Some(Self {
      objects: file.objects.len(),
      sections: ArchiveLevelSpawnSection::of_all(&file),
      bounds: ArchiveBounds::of_points(file.objects.iter().map(|object| &object.position)),
      size: entry.size(),
    })
  }
}
