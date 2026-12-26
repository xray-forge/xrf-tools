use std::path::Path;

use xrf_renderer_contract::{RenderMapCapture, RenderViewportId};

/// Log messages of the level viewer's captures and exports.
pub(crate) struct LevelViewerReport;

impl LevelViewerReport {
  /// Logs that a level map capture has begun.
  pub(crate) fn capturing_map(capture: &RenderMapCapture, viewport: RenderViewportId, path: &Path) {
    log::info!(
      "Capturing a {} by {} level map in viewport {viewport} to '{}'",
      capture.width,
      capture.height,
      path.display()
    );
  }

  /// Logs that a level map was captured.
  pub(crate) fn captured_map(path: &Path) {
    log::info!("Captured a level map: {}", path.display());
  }

  /// Logs that a level map export has begun.
  pub(crate) fn exporting_map(source: &Path, target: &Path) {
    log::info!("Exporting level map '{}' as '{}'", source.display(), target.display());
  }
}
