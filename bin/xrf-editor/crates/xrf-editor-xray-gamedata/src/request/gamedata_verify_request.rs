use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use xray_gamedata::GamedataVerificationType;
use xrf_engine_target::XrayEngineChoice;

/// Request to verify a gamedata project.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct GamedataVerifyRequest {
  /// Gamedata root to verify.
  pub root: PathBuf,
  /// Checks to run, or `None` for every check.
  pub checks: Option<Vec<GamedataVerificationType>>,
  /// Whether a check that would warn fails instead.
  pub is_strict: bool,
  /// Engine the tree is made for, which decides how engine-specific configs are read; `auto` detects it.
  pub engine: XrayEngineChoice,
}
