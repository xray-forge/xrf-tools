use serde::Serialize;
use xray_spawn::{
  SpawnALifeSpawnsChunk, SpawnArtefactSpawnsChunk, SpawnGraphsChunk, SpawnHeaderChunk, SpawnPatrolsChunk,
};

/// One top-level section of a game spawn.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveSpawnSection {
  pub id: u32,
  /// Name of the section, absent for an id the format does not know.
  pub label: Option<String>,
  pub size: u64,
}

impl ArchiveSpawnSection {
  /// Describes every top-level section from its id and size.
  pub fn of_all(sections: &[(u32, u64)]) -> Vec<Self> {
    sections
      .iter()
      .map(|(id, size)| Self {
        id: *id,
        label: Self::find_label(*id).map(ToOwned::to_owned),
        size: *size,
      })
      .collect()
  }

  /// Returns the name of a section id.
  const fn find_label(id: u32) -> Option<&'static str> {
    match id {
      SpawnHeaderChunk::CHUNK_ID => Some("Header"),
      SpawnALifeSpawnsChunk::CHUNK_ID => Some("ALife objects"),
      SpawnArtefactSpawnsChunk::CHUNK_ID => Some("Artefact spawns"),
      SpawnPatrolsChunk::CHUNK_ID => Some("Patrols"),
      SpawnGraphsChunk::CHUNK_ID => Some("Game graph"),
      _ => None,
    }
  }
}
