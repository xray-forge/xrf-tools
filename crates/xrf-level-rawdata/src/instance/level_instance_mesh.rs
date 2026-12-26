/// Mesh of a library object's placement and the compiled sector naming it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LevelInstanceMesh {
  pub name: String,
  /// Compiled sector holding most of the mesh's triangles, or most of the placement's when the mesh took none.
  pub sector: u16,
}
