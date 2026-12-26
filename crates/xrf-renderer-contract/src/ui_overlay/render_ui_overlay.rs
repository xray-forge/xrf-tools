use crate::ui_overlay::render_ui_overlay_mesh::RenderUiOverlayMesh;

/// Overlay that a window draws over everything else, such as a developer tool's interface.
///
/// A host sends the whole overlay on each change, replacing the previous one.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RenderUiOverlay {
  pub meshes: Vec<RenderUiOverlayMesh>,
}
