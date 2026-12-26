use crate::character_finding_kind::CharacterFindingKind;

/// Problem found in a character file that was read anyway.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CharacterFinding {
  /// Kind of the problem.
  pub kind: CharacterFindingKind,
  /// Logical path of the affected file.
  pub logical_path: String,
  /// Message with the repeated id or the read error.
  pub message: String,
}
