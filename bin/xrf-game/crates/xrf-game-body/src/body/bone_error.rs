use std::error::Error;
use std::fmt::{self, Display, Formatter};

/// Reason a creature has no bone of a name.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BoneError {
  /// The creature has no body now.
  NoBody { creature: u64 },
  /// The body has no such bone.
  NoBone { creature: u64, bone: String },
}

impl Display for BoneError {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    match self {
      Self::NoBody { creature } => write!(
        formatter,
        "object {creature} has no body now, so its bones are unknown: leave the bone out"
      ),
      Self::NoBone { creature, bone } => write!(formatter, "the body of object {creature} has no bone '{bone}'"),
    }
  }
}

impl Error for BoneError {}
