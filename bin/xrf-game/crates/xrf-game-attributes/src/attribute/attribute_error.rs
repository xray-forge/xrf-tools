use std::error::Error;
use std::fmt::{self, Display, Formatter};

/// Reason an attribute of a creature is not set.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AttributeError {
  /// The game has no such attribute.
  Unknown { reason: String },
  /// No creature stores a value of the attribute, as its system works it out.
  NotStored { attribute: String },
}

impl Display for AttributeError {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    match self {
      Self::Unknown { reason } => formatter.write_str(reason),
      Self::NotStored { attribute } => write!(formatter, "'{attribute}' has no stored value to set"),
    }
  }
}

impl Error for AttributeError {}
