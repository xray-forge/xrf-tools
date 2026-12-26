use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_renderer_contract::RenderViewportId;

use crate::renderer::Renderer;

/// Returns a spawned object's bounding sphere in a viewport's level: centre, then radius, in renderer space.
///
/// Null until the object's model is drawn.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "locate_spawn_object")]
pub(crate) async fn render_locate_spawn_object(
  renderer: State<'_, Renderer>,
  viewport: RenderViewportId,
  object: u32,
) -> TauriResult<Option<[f32; 4]>> {
  renderer.locate_spawn_object(viewport, object).await
}
