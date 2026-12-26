/// Kind of data in a vertex map, `vmtUV` or `vmtWeight`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditableVMapKind {
  /// Two texture coordinates per entry.
  Uv,
  /// One bone weight per entry; the map is named after the bone's weight map.
  Weight,
  /// Kind the SDK does not name, written back as stored. Never 0 or 1 when read; one built with either writes as
  /// [`Self::Uv`] or [`Self::Weight`].
  Unknown(u8),
}

impl From<u8> for EditableVMapKind {
  fn from(value: u8) -> Self {
    match value {
      0 => Self::Uv,
      1 => Self::Weight,
      other => Self::Unknown(other),
    }
  }
}

impl From<EditableVMapKind> for u8 {
  fn from(kind: EditableVMapKind) -> Self {
    match kind {
      EditableVMapKind::Uv => 0,
      EditableVMapKind::Weight => 1,
      EditableVMapKind::Unknown(value) => value,
    }
  }
}
