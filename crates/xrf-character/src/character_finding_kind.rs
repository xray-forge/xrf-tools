/// Reason a character file or declaration does not load as the engine would.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CharacterFindingKind {
  /// File that failed to open or parse, includes spliced in.
  Unreadable,
  /// File `system.ltx` lists but the tree lacks.
  Missing,
  /// Repeated id, which the engine ignores in favour of the first.
  Duplicate,
}
