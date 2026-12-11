use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use xrf_asset_pipeline::{GamedataProfile, GamedataTargets};

/// What a compile was asked to do.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub(crate) struct GamedataCompileRequest {
  /// The rawdata tree a decompile wrote.
  pub(crate) rawdata: PathBuf,
  /// The gamedata to write: a new directory, or one an earlier compile with the same profile wrote.
  pub(crate) gamedata: PathBuf,
  pub(crate) profile: GamedataProfile,
  /// The kinds and levels to build; every unit where they name none.
  pub(crate) targets: GamedataTargets,
  /// Whether the files of the gamedata no file of the rawdata gives are deleted.
  pub(crate) is_clean: bool,
}
