use std::sync::Arc;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::{SessionId, SessionSnapshot};
use xrf_editor_render::{Renderer, TextureReloads, ViewportShows};
use xrf_level_presentation::{LevelPresentationReport, LevelRenderSource};
use xrf_level_source::SelectedLevel;
use xrf_renderer_contract::{RenderSceneId, RenderViewportId};
use xrf_world::WorldLevelSource;

use crate::level::SelectedLevels;
use crate::render::ShownLevels;

/// Draws the open level in a viewport, or nothing without a session, and returns the drawn scene's id, which the
/// viewport's load reports carry, or none.
///
/// Its tree's shader overrides apply. The source may resolve the level's surfaces, so it is built on the pool. A later
/// show on the same viewport wins over this one.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "show_level")]
#[expect(
  clippy::too_many_arguments,
  reason = "Tauri injects each managed state as an argument of its own"
)]
pub(crate) async fn levels_show_level(
  shows: State<'_, ViewportShows>,
  renderer: State<'_, Renderer>,
  shown: State<'_, ShownLevels>,
  reloads: State<'_, TextureReloads>,
  levels: State<'_, SelectedLevels>,
  assets: State<'_, AssetMountState>,
  execution: State<'_, ExecutionState>,
  viewport: RenderViewportId,
  session_id: Option<SessionId>,
) -> TauriResult<Option<u32>> {
  let ticket: u64 = shows.ask(viewport);
  let source: Option<Arc<dyn WorldLevelSource>> = match session_id {
    Some(session_id) => {
      let level: Arc<SessionSnapshot<SelectedLevel>> = levels.require(session_id)?;

      reloads.watch(&level.roots);
      renderer.override_shaders(&assets.search(&level.roots)?);
      LevelPresentationReport::showing(&level.source, viewport);

      let shown: ShownLevels = ShownLevels::clone(&shown);
      let assets: AssetMountState = AssetMountState::clone(&assets);
      let source: Arc<LevelRenderSource> = execution
        .run_blocking("Showing the level", move || shown.get_source(level, &assets))
        .await?;

      Some(source)
    }
    None => None,
  };

  let scene: Option<RenderSceneId> = shows.show_session(viewport, ticket, source, || {
    session_id.is_some_and(|session_id| levels.require(session_id).is_ok())
  });

  Ok(scene.map(|scene| scene.0))
}
