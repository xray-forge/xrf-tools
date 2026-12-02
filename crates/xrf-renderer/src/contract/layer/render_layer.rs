use crate::contract::layer::render_layer_mesh::RenderLayerMesh;

/// Overlay a window draws over everything else, such as a developer tool's interface, console and stats. Hosts send the
/// whole layer on each change, replacing the previous one.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RenderLayer {
  pub meshes: Vec<RenderLayerMesh>,
}
