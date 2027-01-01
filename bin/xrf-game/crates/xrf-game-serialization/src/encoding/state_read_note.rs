use std::fmt::{self, Display, Formatter};

/// Difference that a tolerant reader accepted.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum StateReadNote {
  /// Field of `owner` in the save that no type reads.
  Skipped { owner: &'static str, field: String },
  /// Field of `owner` missing from the save, read as its default.
  Defaulted { owner: &'static str, field: String },
  /// Item of a list, set or map, dropped because it names a `key` that the game's table `space` no longer has.
  Dropped { space: String, key: String },
}

impl Display for StateReadNote {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    match self {
      Self::Skipped { owner, field } => write!(
        formatter,
        "{owner}'s field '{field}' in the save is read by nothing and skipped"
      ),
      Self::Defaulted { owner, field } => write!(
        formatter,
        "{owner}'s field '{field}' is missing from the save and takes its default"
      ),
      Self::Dropped { space, key } => write!(
        formatter,
        "An entry naming {space} '{key}', which the game no longer has, is dropped"
      ),
    }
  }
}
