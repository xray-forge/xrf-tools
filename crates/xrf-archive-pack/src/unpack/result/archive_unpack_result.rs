use std::time::Duration;

use serde::Serialize;
use xrf_job::JobOutcome;

/// Result of unpacking a whole archive project.
///
/// The paths are for display, formatted by `xrf_fs::format_path`: a name that is not valid Unicode loses characters, so
/// do not open files through them.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveUnpackResult {
  /// Paths of the project's volumes, for display.
  pub archives: Vec<String>,
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub duration: Duration,
  /// Root the files were written under, for display.
  pub destination: String,
  /// Whether the run finished or was cancelled between entries.
  ///
  /// A cancelled run keeps the files it finished, so the destination holds a partial tree.
  pub outcome: JobOutcome,
  /// Number of names in the project, directory rows included, whether or not the run reached them.
  pub files_total: usize,
  /// Number of files written.
  pub files_unpacked: usize,
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub prepare_duration: Duration,
  /// Total bytes of the files written.
  pub unpacked_size: u64,
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub unpack_duration: Duration,
}
