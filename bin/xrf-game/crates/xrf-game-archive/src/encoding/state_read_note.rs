use std::fmt::{self, Display, Formatter};

/// A difference a tolerant reader passed over, which a load reports.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StateReadNote {
  /// A field of `owner` the save holds and no type reads, skipped.
  Skipped { owner: &'static str, field: String },
  /// A field of `owner` a type reads and the save lacks, read as its default.
  Defaulted { owner: &'static str, field: String },
  /// An item of a list, set or map naming game data by a key the game's table `space` no longer has, dropped whole.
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
