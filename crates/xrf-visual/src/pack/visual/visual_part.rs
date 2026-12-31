use crate::data::visual::geometry::visual_geometry::VisualGeometry;
use crate::data::visual::geometry::visual_mesh::VisualMesh;
use crate::data::visual::geometry::visual_submesh::VisualSubmesh;

/// Submesh of a [`VisualPackage`](crate::VisualPackage) that can be drawn, with its geometry and mesh.
#[derive(Clone, Copy, Debug)]
pub struct VisualPart<'a> {
  pub submesh: &'a VisualSubmesh,
  pub geometry: &'a VisualGeometry,
  pub mesh: &'a VisualMesh,
}
