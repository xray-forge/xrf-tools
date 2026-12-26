use std::sync::Arc;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_render::ViewportShows;
use xrf_renderer_contract::RenderViewportId;
use xrf_world::WorldLevelSource;

use crate::describe::TextureDescription;
use crate::surface::{TextureRenderSource, TexturesShowRequest};

/// Shows a texture on a body in a viewport, or clears the viewport without a request.
///
/// Returns the id of the shown scene, which the viewport's load reports carry, or null when nothing was shown.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "show_texture")]
pub(crate) async fn textures_show_texture(
  shows: State<'_, ViewportShows>,
  assets: State<'_, AssetMountState>,
  execution: State<'_, ExecutionState>,
  viewport: RenderViewportId,
  request: Option<TexturesShowRequest>,
) -> TauriResult<Option<u32>> {
  // Taken before the description is awaited, so a newer request is never replaced by this one.
  let ticket: u64 = shows.ask(viewport);
  let source: Option<Arc<dyn WorldLevelSource>> = match request {
    Some(request) => {
      log::info!(
        "Showing texture '{}' in native viewport {viewport} on a {:?}",
        request.source.label(),
        request.shape
      );

      let assets: AssetMountState = AssetMountState::clone(&assets);
      let source: TextureRenderSource = execution
        .run_blocking("Describing a texture surface", move || {
          let description: TextureDescription =
            TextureDescription::describe_in(&assets, request.source.clone(), request.roots.clone())?;

          TauriResult::Ok(TextureRenderSource::new(&description, &request, assets))
        })
        .await??;

      Some(Arc::new(source))
    }
    None => None,
  };

  Ok(shows.show(viewport, ticket, source).map(|scene| scene.0))
}
