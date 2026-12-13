use std::fmt::{self, Display, Formatter};

/// A difference a tolerant reader passed over: a field of `owner` the save holds and no type reads, or one a type reads
/// and the save lacks, read as its default.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StateReadNote {
  pub owner: &'static str,
  pub field: String,
  pub is_skipped: bool,
}

impl Display for StateReadNote {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    let Self {
      owner,
      field,
      is_skipped,
    } = self;

    match is_skipped {
      true => write!(
        formatter,
        "{owner}'s field '{field}' in the save is read by nothing and skipped"
      ),
      false => write!(
        formatter,
        "{owner}'s field '{field}' is missing from the save and takes its default"
      ),
    }
  }
}
