use std::time::Instant;

use xrf_editor_core::session::SessionSnapshot;
use xrf_renderer_contract::RenderViewportId;

use crate::scene::{SceneSource, SelectedScene};

/// Log messages for opening and showing scenes; level messages are `LevelReport`'s.
pub(crate) struct SceneReport;

impl SceneReport {
  /// Logs that a scene open has begun.
  pub(crate) fn opening(source: &SceneSource) {
    log::info!("Opening scene: {}", source.path);
  }

  /// Logs what a scene open read, and each part file the editor would skip or refuse.
  pub(crate) fn opened(opened: &SessionSnapshot<SelectedScene>, started: Instant) {
    let scene: &SelectedScene = &opened.value;

    log::info!(
      "Opened scene {} in {}: {} tools, {} loaded, {} inputs read",
      scene.source.path,
      xrf_units::format_duration(started.elapsed()),
      scene.tools.len(),
      scene.scene.tools.len(),
      opened.inputs.len()
    );

    for finding in &scene.findings {
      log::warn!(
        "Scene {} skips {} of tool '{}': {}",
        scene.source.path,
        finding.file.as_deref().unwrap_or("the objects"),
        finding.tool,
        finding.message
      );
    }
  }

  /// Logs that a scene is shown in a viewport, and its texture source.
  pub(crate) fn showing(scene: &SelectedScene, viewport: RenderViewportId) {
    log::info!(
      "Showing scene {} in native viewport {viewport}, its textures from {}",
      scene.source.path,
      scene.game.roots.describe()
    );
  }

  /// Logs that a library object failed to read or compile, so its placements draw nothing.
  pub(crate) fn undrawn_object(reference: &str, reason: &str) {
    log::warn!("Scene library object '{reference}' is not drawn: {reason}");
  }
}
