use serde::{Deserialize, Serialize};
use xrf_vfs::XrayRoots;

/// Request to verify configs.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub(crate) struct ConfigsVerifyRequest {
  /// Trees to search, each with its mount mode.
  pub roots: XrayRoots,
  /// Scope inside those trees, or null for all of them.
  pub prefix: Option<String>,
  /// Whether to resolve configs with the DLTX patch dialect.
  pub is_dltx: bool,
  /// Whether to also report what breaks only on a case-sensitive file system, such as an include with another case.
  ///
  /// The vanilla game data has such includes.
  pub is_strict: bool,
}
