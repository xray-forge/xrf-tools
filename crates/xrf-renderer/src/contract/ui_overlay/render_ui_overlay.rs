use crate::contract::ui_overlay::render_ui_overlay_mesh::RenderUiOverlayMesh;

/// Overlay a window draws over everything else, such as a developer tool's interface, console and stats. Hosts send the
/// whole UI overlay on each change, replacing the previous one.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RenderUiOverlay {
  pub meshes: Vec<RenderUiOverlayMesh>,
}
