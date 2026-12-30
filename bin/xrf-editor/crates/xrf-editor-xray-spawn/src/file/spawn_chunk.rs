use serde::Serialize;
use xray_spawn::{SpawnALifeSpawnsChunk, SpawnArtefactSpawnsChunk, SpawnGraphsChunk, SpawnPatrolsChunk};

/// One large chunk of an opened spawn, tagged by the `kind` that [`crate::SpawnChunkKind`] names.
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SpawnChunk {
  AlifeSpawn(SpawnALifeSpawnsChunk),
  ArtefactSpawn(SpawnArtefactSpawnsChunk),
  Patrols(SpawnPatrolsChunk),
  Graphs(SpawnGraphsChunk),
}
