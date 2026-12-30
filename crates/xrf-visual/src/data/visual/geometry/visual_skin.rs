use serde::Serialize;
use xrf_mesh::MeshSkin;

use crate::data::visual::geometry::visual_section::VisualSection;

/// Buffer sections of one submesh's skinning links: [`VisualSkin::LINKS`] bone indices and as many weights per vertex.
///
/// A vertex with fewer links is padded with bone 0 at weight 0.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VisualSkin {
  pub indices: VisualSection,
  pub weights: VisualSection,
}

impl VisualSkin {
  /// Links per vertex, the width of a `vec4` skin attribute.
  pub const LINKS: usize = MeshSkin::LINKS;
}
