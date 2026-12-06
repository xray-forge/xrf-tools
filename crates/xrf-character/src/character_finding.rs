use crate::character_finding_kind::CharacterFindingKind;

/// Problem found in a character file that was read anyway.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CharacterFinding {
  /// What went wrong.
  pub kind: CharacterFindingKind,
  /// Logical path of the affected file.
  pub logical_path: String,
  /// Message naming the id or carrying the invalid error.
  pub message: String,
}
