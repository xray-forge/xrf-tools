use std::sync::Arc;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::{SessionId, SessionSnapshot};
use xrf_editor_render::{Renderer, TextureReloads, ViewportShows};
use xrf_renderer_contract::{RenderSceneId, RenderViewportId};
use xrf_world::WorldSceneSource;

use crate::report::SceneReport;
use crate::scene::{SceneRenderSource, SelectedScene, SelectedScenes, ShownScenes};

/// Draws the open scene in a viewport, or nothing without a session, and returns the drawn scene's id, which the
/// viewport's load reports carry, or none.
///
/// Each object's model is compiled from its `.object` on demand, with textures and shader overrides from the scene's
/// game data. A later show on the same viewport wins over this one.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "show_scene")]
#[expect(
  clippy::too_many_arguments,
  reason = "Tauri injects each managed state as an argument of its own"
)]
pub(crate) async fn levels_show_scene(
  shows: State<'_, ViewportShows>,
  renderer: State<'_, Renderer>,
  shown: State<'_, ShownScenes>,
  reloads: State<'_, TextureReloads>,
  scenes: State<'_, SelectedScenes>,
  assets: State<'_, AssetMountState>,
  execution: State<'_, ExecutionState>,
  viewport: RenderViewportId,
  session_id: Option<SessionId>,
) -> TauriResult<Option<u32>> {
  let ticket: u64 = shows.ask(viewport);
  let source: Option<Arc<dyn WorldSceneSource>> = match session_id {
    Some(session_id) => {
      let scene: Arc<SessionSnapshot<SelectedScene>> = scenes.require(session_id)?;

      reloads.watch(&scene.game.roots);
      renderer.override_shaders(&assets.search(&scene.game.roots)?);
      SceneReport::showing(&scene, viewport);

      let shown: ShownScenes = ShownScenes::clone(&shown);
      let assets: AssetMountState = AssetMountState::clone(&assets);
      let source: Arc<SceneRenderSource> = execution
        .run_blocking("Showing the scene", move || shown.get_source(scene, &assets))
        .await?;

      Some(source)
    }
    None => None,
  };

  let scene: Option<RenderSceneId> = shows.show_session(viewport, ticket, source, || {
    session_id.is_some_and(|session_id| scenes.require(session_id).is_ok())
  });

  Ok(scene.map(|scene| scene.0))
}
