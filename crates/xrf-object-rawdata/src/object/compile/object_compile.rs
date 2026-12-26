use crate::object::compile::tangent_method::TangentMethod;

/// Compiled bytes of an editable object, an OGF or a detail model, with the counts of its geometry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObjectCompile {
  pub bytes: Vec<u8>,
  pub children: usize,
  pub vertices: usize,
  pub faces: usize,
  /// Faces left out: degenerate once packed or, in a skeleton or a detail model, repeating a kept one.
  pub dropped_faces: usize,
  /// Tangent method of the vertices, or `None` for a static visual or a detail model, which store no tangents.
  pub tangents: Option<TangentMethod>,
}
