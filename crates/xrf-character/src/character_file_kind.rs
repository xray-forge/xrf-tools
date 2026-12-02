/// Kind of declarations a character file holds.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CharacterFileKind {
  /// Character description declaring `specific_character` elements.
  Characters,
  /// Profile list declaring `character` elements.
  Profiles,
}
