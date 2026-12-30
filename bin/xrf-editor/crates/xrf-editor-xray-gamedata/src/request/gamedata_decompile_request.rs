use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Request to decompile a gamedata into a rawdata tree.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub(crate) struct GamedataDecompileRequest {
  /// Gamedata to decompile, read as a complete root.
  pub(crate) gamedata: PathBuf,
  /// Rawdata tree to write: a new directory, or one an earlier decompile wrote.
  pub(crate) rawdata: PathBuf,
}
