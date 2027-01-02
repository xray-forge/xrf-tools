use std::sync::Arc;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::session::{SessionId, SessionSnapshot};
use xrf_editor_render::{Renderer, TextureReloads, ViewportShows};
use xrf_icon_renderer::ModelScene;
use xrf_renderer_contract::RenderViewportId;
use xrf_world::WorldSceneSource;

use crate::model::{SelectedVisual, VisualModels};

/// Shows the open model in a viewport, or clears the viewport for a null session, and returns the scene drawn.
///
/// `detail` runs from 0, the finest level, to 1, the coarsest. The viewport's load reports carry the returned scene
/// number, which is null when nothing is shown. The model's tree supplies the shader overrides. A slower earlier
/// request never replaces a later one.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "show_model")]
#[expect(
  clippy::too_many_arguments,
  reason = "Tauri injects each managed state as an argument of its own"
)]
pub(crate) async fn visuals_show_model(
  shows: State<'_, ViewportShows>,
  renderer: State<'_, Renderer>,
  reloads: State<'_, TextureReloads>,
  models: State<'_, VisualModels>,
  assets: State<'_, AssetMountState>,
  viewport: RenderViewportId,
  session_id: Option<SessionId>,
  detail: f32,
) -> TauriResult<Option<u32>> {
  let ticket: u64 = shows.ask(viewport);
  let source: Option<Arc<dyn WorldSceneSource>> = match session_id {
    Some(session_id) => {
      let visual: Arc<SessionSnapshot<SelectedVisual>> = models.require(session_id)?;

      reloads.watch(&visual.description.roots);
      renderer.override_shaders(&assets.search(&visual.description.roots)?);

      log::info!(
        "Showing model '{}' in native viewport {viewport} at detail {detail}",
        visual.description.source.label()
      );

      Some(Arc::new(ModelScene::new(
        Arc::clone(&visual.model),
        Arc::clone(assets.get_host()),
        detail,
      )))
    }
    None => None,
  };

  Ok(shows.show(viewport, ticket, source).map(|scene| scene.0))
}
