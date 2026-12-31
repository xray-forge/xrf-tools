use crate::mesh_detail_level::MeshDetailLevel;
use crate::mesh_skin::MeshSkin;
use crate::mesh_tangents::MeshTangents;

/// One surface of a model: its vertices, its triangles and the name of its material.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
  /// Name of the material, or `None` for a surface that names none.
  pub material: Option<String>,
  pub positions: Vec<[f32; 3]>,
  /// Unit normal of each vertex.
  pub normals: Vec<[f32; 3]>,
  /// Authored tangents, or `None` for a mesh whose tangents follow from its uvs.
  pub tangents: Option<MeshTangents>,
  /// Texture coordinates of each vertex, with rows from the top.
  pub uvs: Vec<[f32; 2]>,
  /// Bones that move each vertex, or `None` for a rigid mesh.
  pub skin: Option<MeshSkin>,
  /// Three vertices a triangle, clockwise from outside.
  pub indices: Vec<u32>,
  /// Runs of `indices` to draw, finest first; empty for a mesh drawn whole.
  pub detail_levels: Vec<MeshDetailLevel>,
}

impl Mesh {
  /// Returns whether each vertex has a value of every attribute that the mesh carries.
  pub fn is_whole(&self) -> bool {
    let count: usize = self.positions.len();

    self.normals.len() == count
      && self.uvs.len() == count
      && self
        .tangents
        .as_ref()
        .is_none_or(|it| it.tangents.len() == count && it.binormals.len() == count)
      && self
        .skin
        .as_ref()
        .is_none_or(|it| it.bones.len() == count && it.weights.len() == count)
  }
}
