use xrf_mesh::MeshSkin;

/// Vertices and triangles of one submesh in renderer space, as [`VisualPacker`](crate::VisualPacker) makes them of a
/// [`Mesh`](xrf_mesh::Mesh).
///
/// Every list but `indices` has a value for each vertex.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VisualMesh {
  pub positions: Vec<[f32; 3]>,
  pub normals: Vec<[f32; 3]>,
  /// Direction in which `u` grows: the authored one, or that of the uvs.
  pub tangents: Vec<[f32; 3]>,
  /// Direction in which `v` grows.
  pub binormals: Vec<[f32; 3]>,
  pub uvs: Vec<[f32; 2]>,
  /// Bones that move each vertex, or `None` for a mesh drawn as stored.
  pub skin: Option<MeshSkin>,
  /// Three vertices a triangle, counter-clockwise from outside, of every detail level.
  pub indices: Vec<u32>,
}
