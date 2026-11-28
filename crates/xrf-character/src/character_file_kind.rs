/// What a character file declares: specific characters or profiles.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CharacterFileKind {
  /// A character description, declaring `specific_character` elements.
  Characters,
  /// A profile list, declaring profile `character` elements.
  Profiles,
}
