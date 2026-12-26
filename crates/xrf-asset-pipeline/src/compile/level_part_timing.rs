use std::time::Duration;

use serde::Serialize;
use xrf_vfs::XrayLogicalPath;

use crate::compile::level_step_timing::LevelStepTiming;

/// Timing of one level part in a compile, with the steps it ran.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelPartTiming {
  #[cfg_attr(feature = "typescript-bindings", specta(type = String))]
  pub level: XrayLogicalPath,
  /// Name of the part, as in the record.
  pub part: String,
  /// Start time, counted from the start of the compile.
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub start: Duration,
  /// Time it took, including any part built again for it.
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub duration: Duration,
  /// Steps it ran; empty for the build and for a part left up to date.
  pub steps: Vec<LevelStepTiming>,
}
