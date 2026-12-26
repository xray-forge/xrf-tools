use crate::data::geometry::ogf_vertex_data::OgfVertexData;

/// Contents of an OGF vertex chunk: the format tag, the declared count, and the vertices when the format is known.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct OgfVertices {
  pub(crate) format: u32,
  pub(crate) count: u32,
  pub(crate) data: Option<OgfVertexData>,
}

impl OgfVertices {
  /// Returns the bone indices of every vertex in stored order, none for static vertices.
  pub(crate) fn collect_bone_indices(&self) -> Vec<u16> {
    match &self.data {
      Some(OgfVertexData::Skinned(vertices)) => vertices
        .iter()
        .flat_map(|vertex| vertex.links.iter().map(|link| link.bone))
        .collect(),
      _ => Vec::new(),
    }
  }
}
