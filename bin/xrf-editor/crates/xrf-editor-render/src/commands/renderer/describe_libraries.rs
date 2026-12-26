use tauri::State;
use xrf_renderer_contract::RenderLibraries;

use crate::renderer::Renderer;

/// Returns the versions of the graphics libraries shipped with the renderer; currently only the DLSS runtime.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "describe_libraries")]
pub(crate) fn render_describe_libraries(renderer: State<'_, Renderer>) -> RenderLibraries {
  renderer.describe_libraries()
}
