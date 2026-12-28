/// Colour of the base texture and the references of the detail objects planted on it, `m_ColorIndices`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditableDetailColorIndex {
  pub color: u32,
  pub objects: Vec<String>,
}
