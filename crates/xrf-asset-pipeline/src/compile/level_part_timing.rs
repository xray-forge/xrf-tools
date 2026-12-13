use std::time::Duration;

use serde::Serialize;
use xrf_vfs::XrayLogicalPath;

use crate::compile::level_step_timing::LevelStepTiming;

/// When one part of a level settled in a compile and how long it took, with the steps it ran.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelPartTiming {
  #[cfg_attr(feature = "typescript-bindings", specta(type = String))]
  pub level: XrayLogicalPath,
  /// The part's name, as a record's unit carries it.
  pub part: String,
  /// When it started, from the compile's start.
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub start: Duration,
  /// How long it took, a part built again for it included.
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub duration: Duration,
  /// The steps it ran, none where it was left up to date or is the build.
  pub steps: Vec<LevelStepTiming>,
}
