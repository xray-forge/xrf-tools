/// Why a character file, or a declaration in one, did not read as the engine would load it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CharacterFindingKind {
  /// A file that did not open or parse, its includes spliced in.
  Unreadable,
  /// A file `system.ltx` lists that the tree does not hold.
  Missing,
  /// A second declaration of an id, which the engine ignores for the first.
  Duplicate,
}
