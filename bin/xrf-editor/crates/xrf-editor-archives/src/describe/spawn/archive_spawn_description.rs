use serde::Serialize;
use xray_spawn::SpawnHeaderChunk;

use crate::describe::source::ArchiveEntryReader;
use crate::describe::spawn::archive_spawn_section::ArchiveSpawnSection;

/// Description of a game spawn, from its header and the sizes of its sections.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveSpawnDescription {
  pub version: u32,
  /// Guid of this build of the spawn, which saved games are bound to.
  pub guid: String,
  /// Guid of the game graph the spawn was built against.
  pub graph_guid: String,
  pub objects: u32,
  pub levels: u32,
  /// Top-level sections with their sizes, in file order.
  pub sections: Vec<ArchiveSpawnSection>,
  pub size: u64,
}

impl ArchiveSpawnDescription {
  /// Reads the game spawn of an opened entry, or returns `None` for another kind of `.spawn`. It reads only the chunk
  /// headers and the header chunk.
  pub fn of_entry(entry: &mut ArchiveEntryReader) -> Option<Self> {
    let size: u64 = entry.size();
    let sections: Vec<(u32, u64)> = entry.read_sections().ok()?;
    let header: SpawnHeaderChunk = entry.read_spawn_header().ok().flatten()?;

    Some(Self {
      version: header.version,
      guid: header.guid.to_string(),
      graph_guid: header.graph_guid.to_string(),
      objects: header.objects_count,
      levels: header.levels_count,
      sections: ArchiveSpawnSection::of_all(&sections),
      size,
    })
  }
}
