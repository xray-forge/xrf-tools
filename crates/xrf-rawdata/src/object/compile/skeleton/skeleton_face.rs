use xrf_editable_object::EditableSurface;
use xrf_geometry::MeshVertexBone;
use xrf_math::{Vector2d, Vector3d};

use crate::object::compile::skeleton::skin_corner::SkinCorner;

/// A face of a skeleton with no mesh behind it, its three corners following one bone whole, as the Level Editor gives
/// the export each face of a breakable part (`SBPart::Export`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SkeletonFace<'a> {
  pub surface: &'a EditableSurface,
  /// The bone's index among the skeleton's.
  pub bone: u16,
  pub positions: &'a [Vector3d; 3],
  pub normals: &'a [Vector3d; 3],
  pub texture_coordinates: &'a [Vector2d; 3],
}

impl SkeletonFace<'_> {
  /// The face's corners as the export reads them from a mesh.
  pub(crate) fn get_corners(&self) -> [SkinCorner; 3] {
    std::array::from_fn(|corner| SkinCorner {
      position: self.positions[corner],
      normal: self.normals[corner],
      texture_coordinate: self.texture_coordinates[corner],
      weights: vec![MeshVertexBone {
        bone: self.bone,
        weight: 1.0,
      }],
    })
  }
}
