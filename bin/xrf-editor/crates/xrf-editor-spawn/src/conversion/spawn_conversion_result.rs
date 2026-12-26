use std::path::PathBuf;

use serde::Serialize;
use xrf_job::JobOutcome;

use crate::conversion::SpawnConversion;

/// Destination and outcome of a spawn conversion.
#[derive(Debug, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct SpawnConversionResult {
  pub operation: SpawnConversion,
  pub destination: PathBuf,
  pub outcome: JobOutcome,
}
