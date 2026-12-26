use crate::mesh::mesh_vertex::MeshVertex;

/// A split's vertices and the faces that index them: 32-bit until the tangents are found, 16-bit once the split is cut
/// into an OGF's children.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh<Index> {
  pub vertices: Vec<MeshVertex>,
  pub faces: Vec<[Index; 3]>,
}
