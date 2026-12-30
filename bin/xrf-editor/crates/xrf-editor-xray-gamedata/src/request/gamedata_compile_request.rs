use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use xray_asset_pipeline::{GamedataProfile, GamedataTargets};

/// Request to compile a rawdata tree into a gamedata.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub(crate) struct GamedataCompileRequest {
  /// Rawdata tree that a decompile wrote.
  pub(crate) rawdata: PathBuf,
  /// Gamedata to write: a new directory, or one an earlier compile with the same profile wrote.
  pub(crate) gamedata: PathBuf,
  pub(crate) profile: GamedataProfile,
  /// Kinds and levels to build; all of them when empty.
  pub(crate) targets: GamedataTargets,
  /// Whether to delete gamedata files that no rawdata file produces.
  pub(crate) is_clean: bool,
}
