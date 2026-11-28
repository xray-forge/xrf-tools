use crate::character_finding_kind::CharacterFindingKind;

/// Something worth reporting about character files that were read anyway: the file it concerns and what went wrong.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CharacterFinding {
  /// What went wrong.
  pub kind: CharacterFindingKind,
  /// The logical path of the file it concerns: the one that did not read, is missing, or declares an id again.
  pub logical_path: String,
  /// The finding in words, naming the id or carrying the read error.
  pub message: String,
}
