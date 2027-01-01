use std::ops::Range;

use xrf_material::Material;
use xrf_mesh::MeshSkin;

/// Mesh of a model to pack, borrowed from its owner, in model space on the renderer's axes.
///
/// Every list but `indices` has a value for each vertex.
#[derive(Clone, Debug)]
pub struct StaticMeshDescription<'a> {
  pub positions: &'a [[f32; 3]],
  pub normals: &'a [[f32; 3]],
  /// Direction in which `u` grows.
  pub tangents: &'a [[f32; 3]],
  /// Direction in which `v` grows.
  pub binormals: &'a [[f32; 3]],
  pub uvs: &'a [[f32; 2]],
  /// Bones that move each vertex, or `None` for a mesh that stands still on its model.
  pub skin: Option<&'a MeshSkin>,
  /// Three vertices a triangle, counter-clockwise from outside, of every detail level.
  pub indices: &'a [u32],
  /// Range of `indices` to pack, that of one detail level.
  pub drawn: Range<usize>,
  pub material: Material,
}
