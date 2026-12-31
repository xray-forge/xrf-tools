use xrf_mesh::Mesh;

/// Part of a glTF model as the game draws it.
#[derive(Clone, Debug, PartialEq)]
pub struct ModelPart {
  pub mesh: Mesh,
  /// Image that the file gives its material for the base colour, by its place in the document's list; `None` for a part
  /// drawn with another material than its own.
  pub base_color_image: Option<usize>,
}
