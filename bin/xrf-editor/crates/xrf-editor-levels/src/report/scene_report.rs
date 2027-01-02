use std::fmt::Display;
use std::time::Instant;

use xrf_editor_core::session::SessionSnapshot;
use xrf_renderer_contract::{RenderSceneId, RenderViewportId};
use xrf_world::WorldLevelParts;

use crate::scene::{SceneSource, SelectedScene};

/// Log messages for opening, showing and following scenes; `LevelReport` has those of levels.
pub(crate) struct SceneReport;

impl SceneReport {
  /// Logs that a scene open has begun.
  pub(crate) fn opening(source: &SceneSource) {
    log::info!("Opening scene: {}", source.path);
  }

  /// Logs the contents a scene open read, and each part file the editor would skip or refuse.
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

  /// Logs that a scene is shown in a viewport, with its texture source.
  pub(crate) fn showing(scene: &SelectedScene, viewport: RenderViewportId) {
    log::info!(
      "Showing scene {} in native viewport {viewport}, its textures from {}",
      scene.source.path,
      scene.game.roots.describe()
    );
  }

  /// Logs that a shown scene keeps its picture while its session reads the scene again.
  pub(crate) fn follow_deriving(scene: &SelectedScene) {
    log::info!(
      "Scene {} stays as drawn while its session reads it again",
      scene.source.path
    );
  }

  /// Logs that a shown scene keeps its picture because the session kept the snapshot at `revision`.
  pub(crate) fn follow_kept(scene: &SelectedScene, revision: impl Display) {
    log::info!(
      "Scene {} stays as drawn: its session kept revision {revision}",
      scene.source.path
    );
  }

  /// Logs that a shown scene followed its session to `revision`, reloading `reload`.
  pub(crate) fn followed(
    scene: &SelectedScene,
    revision: impl Display,
    shown: Option<RenderSceneId>,
    reload: WorldLevelParts,
  ) {
    log::info!(
      "Scene {} follows revision {revision} in scene {shown:?}: reloading {reload:?}",
      scene.source.path
    );
  }

  /// Logs that a library object failed to read or compile, so its placements draw nothing.
  pub(crate) fn undrawn_object(reference: &str, reason: &str) {
    log::warn!("Scene library object '{reference}' is not drawn: {reason}");
  }
}
