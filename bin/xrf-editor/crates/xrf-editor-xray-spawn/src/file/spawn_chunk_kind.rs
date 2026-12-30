use serde::{Deserialize, Serialize};

/// Kind of a large chunk to read from an opened spawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum SpawnChunkKind {
  AlifeSpawn,
  ArtefactSpawn,
  Patrols,
  Graphs,
}
