use std::path::PathBuf;

use serde::Deserialize;
use serde_json::Value;

use crate::tests::game_crate_tiers::metadata::cargo_dependency::CargoDependency;

#[derive(Deserialize)]
pub(crate) struct CargoPackage {
  pub(crate) name: String,
  pub(crate) manifest_path: PathBuf,
  pub(crate) dependencies: Vec<CargoDependency>,
  /// `[package.metadata]` of the manifest, `null` without one.
  pub(crate) metadata: Value,
}
