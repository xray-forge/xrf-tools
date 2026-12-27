use serde::{Deserialize, Serialize};

/// Word that a value takes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameWordDescription {
  /// The word as a definition writes it.
  pub name: String,
  /// Meaning of the word.
  pub about: String,
}
