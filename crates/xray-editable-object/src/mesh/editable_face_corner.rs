/// Corner of a face, `st_FaceVert`: a point, and the vertex map entries that give its UV and weights.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EditableFaceCorner {
  /// Index into the mesh's points.
  pub point: u32,
  /// Index into the mesh's vertex map references.
  pub vmap_reference: u32,
}
