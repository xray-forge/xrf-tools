use serde::Serialize;
use xrf_job::JobOutcome;

/// Outcome of a level map capture: written whole, or cancelled with nothing written.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptureOutcome {
  pub outcome: JobOutcome,
  /// Width of the written map, in pixels; 0 when cancelled.
  pub width: u32,
  pub height: u32,
}

impl CaptureOutcome {
  /// Creates the outcome of a cancelled capture, which wrote nothing.
  pub fn cancelled() -> Self {
    Self {
      outcome: JobOutcome::Cancelled,
      width: 0,
      height: 0,
    }
  }
}
