use std::sync::Arc;

use crate::data::visual::geometry::visual_mesh::VisualMesh;
use crate::data::visual::visual_description::VisualDescription;
use crate::pack::visual::visual_part::VisualPart;

/// Packed visual: its description and its meshes.
#[derive(Clone, Debug)]
pub struct VisualPackage {
  pub description: VisualDescription,
  /// Mesh of each submesh, in order, or `None` for a skipped one. Clones of a package share them, and so do its
  /// poses where no bone moves a mesh.
  pub meshes: Vec<Option<Arc<VisualMesh>>>,
}

impl VisualPackage {
  /// Returns the submeshes that can be drawn, in order.
  pub fn list_drawn(&self) -> impl Iterator<Item = VisualPart<'_>> {
    debug_assert_eq!(
      self.description.submeshes.len(),
      self.meshes.len(),
      "a package has a mesh or `None` for each submesh"
    );

    self
      .description
      .submeshes
      .iter()
      .zip(&self.meshes)
      .filter_map(|(submesh, mesh)| {
        Some(VisualPart {
          submesh,
          geometry: submesh.geometry()?,
          mesh: mesh.as_deref()?,
        })
      })
  }
}
