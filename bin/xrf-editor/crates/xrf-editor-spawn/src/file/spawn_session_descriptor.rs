use std::path::PathBuf;

use serde::Serialize;
use xray_spawn::SpawnHeaderChunk;

/// Path and header of an opened spawn, without its large chunks.
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct SpawnSessionDescriptor {
  pub path: PathBuf,
  pub header: SpawnHeaderChunk,
}
