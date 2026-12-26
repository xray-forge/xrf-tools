/// Mesh of one surface built in code, in renderer space and counter-clockwise from outside.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VisualMesh {
  pub texture_name: Option<String>,
  pub shader_name: Option<String>,
  pub positions: Vec<[f32; 3]>,
  /// Unit normal of each vertex.
  pub normals: Vec<[f32; 3]>,
  pub uvs: Vec<[f32; 2]>,
  pub indices: Vec<u16>,
}
