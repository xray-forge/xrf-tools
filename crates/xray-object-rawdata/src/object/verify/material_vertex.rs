use xray_ogf::{OgfStaticVertex, OgfVertex};
use xrf_collections::BTreeMap;
use xrf_geometry::MeshVertexBone;
use xrf_math::{Vector2d, Vector3d};

/// Vertex of a skinned or a static child as compared, without bones for a static one.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct MaterialVertex {
  pub(crate) position: Vector3d,
  pub(crate) normal: Vector3d,
  pub(crate) texture_coordinate: Vector2d,
  /// Bones by ascending index, with the padding links of the layout summed away.
  ///
  /// A layout pads a narrower vertex with repeated or empty links, which the engine blends to the same pose.
  pub(crate) bones: Vec<MeshVertexBone>,
}

impl MaterialVertex {
  /// Summed weight at or below which a bone is padding.
  const NEGLIGIBLE_WEIGHT: f32 = 1e-6;
}

impl From<&OgfVertex> for MaterialVertex {
  fn from(vertex: &OgfVertex) -> Self {
    let mut summed: BTreeMap<u16, f32> = BTreeMap::new();

    for link in &vertex.links {
      *summed.entry(link.bone).or_default() += link.weight;
    }

    Self {
      position: vertex.position,
      normal: vertex.normal,
      texture_coordinate: Vector2d::new(vertex.texture_u, vertex.texture_v),
      bones: summed
        .into_iter()
        .filter(|(_, weight)| *weight > Self::NEGLIGIBLE_WEIGHT)
        .map(|(bone, weight)| MeshVertexBone { bone, weight })
        .collect(),
    }
  }
}

impl From<&OgfStaticVertex> for MaterialVertex {
  /// Reads a missing normal or texture coordinate set as zero, which no exported vertex carries.
  fn from(vertex: &OgfStaticVertex) -> Self {
    Self {
      position: vertex.position,
      normal: vertex.normal.unwrap_or(Vector3d::ZERO),
      texture_coordinate: match vertex.texture_coordinates.list_sets().next() {
        Some([u, v, ..]) => Vector2d::new(*u, *v),
        _ => Vector2d::ZERO,
      },
      bones: Vec::new(),
    }
  }
}
