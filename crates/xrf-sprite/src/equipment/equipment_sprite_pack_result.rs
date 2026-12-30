use std::path::PathBuf;
use std::time::Duration;

use serde::Serialize;
use xrf_job::JobOutcome;

#[derive(Debug, Default, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct EquipmentSpritePackResult {
  /// Whether the run finished or was cancelled between sections.
  pub outcome: JobOutcome,
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub duration: Duration,
  pub saved_at: PathBuf,
  pub saved_width: u32,
  pub saved_height: u32,
  /// Whether the icons were drawn over the sheet that was there, which keeps everything else it shows.
  pub is_update: bool,
  pub packed_count: u32,
  pub skipped_count: u32,
}
