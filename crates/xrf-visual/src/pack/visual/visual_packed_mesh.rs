use std::sync::Arc;

use crate::data::visual::geometry::visual_mesh::VisualMesh;
use crate::data::visual::geometry::visual_submesh_content::VisualSubmeshContent;
use crate::pack::visual::visual_skip::VisualSkip;

/// Outcome of packing one mesh: what describes it, and what is drawn of it.
pub(crate) struct VisualPackedMesh {
  pub(crate) content: VisualSubmeshContent,
  /// Mesh to draw, or `None` for a skipped one.
  pub(crate) mesh: Option<Arc<VisualMesh>>,
}

impl From<VisualSkip> for VisualPackedMesh {
  fn from(skip: VisualSkip) -> Self {
    Self {
      content: skip.into(),
      mesh: None,
    }
  }
}
