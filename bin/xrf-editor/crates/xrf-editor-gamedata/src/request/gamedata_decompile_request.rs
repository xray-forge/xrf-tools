use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// What a decompile was asked to do.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub(crate) struct GamedataDecompileRequest {
  /// The gamedata to decompile, read as its own root.
  pub(crate) gamedata: PathBuf,
  /// The rawdata tree to write: a new directory, or one an earlier decompile wrote.
  pub(crate) rawdata: PathBuf,
}
