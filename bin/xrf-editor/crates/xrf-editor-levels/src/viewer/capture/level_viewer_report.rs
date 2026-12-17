use std::path::Path;

use xrf_renderer_contract::{RenderMapCapture, RenderViewportId};

/// What the level viewer says to the log, in one place rather than beside each command that says it.
pub(crate) struct LevelViewerReport;

impl LevelViewerReport {
  /// That a level map capture has begun.
  pub(crate) fn capturing_map(capture: &RenderMapCapture, viewport: RenderViewportId, path: &Path) {
    log::info!(
      "Capturing a {} by {} level map in viewport {viewport} to '{}'",
      capture.width,
      capture.height,
      path.display()
    );
  }

  /// That a level map is captured.
  pub(crate) fn captured_map(path: &Path) {
    log::info!("Captured a level map: {}", path.display());
  }

  /// That a level map is exported.
  pub(crate) fn exporting_map(source: &Path, target: &Path) {
    log::info!("Exporting level map '{}' as '{}'", source.display(), target.display());
  }
}
