/// Kind of occluder. The Build writes the object as this instead of level geometry, and the Level Editor draws it so
/// (`CEditableObject::Render`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditableOccluder {
  /// `eoHOM`: sight, written to `level.hom`.
  Hom,
  /// `eoSoundOccluder`: sound, written to `level.som`.
  Sound,
}
