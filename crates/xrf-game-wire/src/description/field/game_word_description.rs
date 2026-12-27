use serde::{Deserialize, Serialize};

/// Word that a definition's value or a setting takes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameWordDescription {
  /// The word as a file writes it.
  pub name: String,
  /// Meaning of the word.
  pub about: String,
}
