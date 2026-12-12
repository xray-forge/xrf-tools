use std::fmt::{Display, Formatter, Result};

/// Why a definition was not added: its key is taken, no id is left, or it acts on an attribute in a way that changes
/// nothing, which the game refuses at its start rather than let an item do nothing in play.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EffectRefusal {
  /// Another definition holds the key.
  KeyTaken { key: String },
  /// Every id is taken.
  Full { key: String },
  /// An instant change to an attribute that has no value to change: a configured one, a rate whose base its reader
  /// gives, or one the registry does not know.
  NotChangeable { key: String, attribute: String },
  /// A modifier on an attribute whose modifiers no system reads: an owned one, kept apart from its row, or one the
  /// registry does not know.
  NotModifiable { key: String, attribute: String },
}

impl Display for EffectRefusal {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
    match self {
      Self::KeyTaken { key } => write!(formatter, "effect '{key}' is defined already"),
      Self::Full { key } => write!(formatter, "effect '{key}' finds no id left"),
      Self::NotChangeable { key, attribute } => write!(
        formatter,
        "effect '{key}' changes '{attribute}' at once, which has no value to change"
      ),
      Self::NotModifiable { key, attribute } => write!(
        formatter,
        "effect '{key}' modifies '{attribute}', whose modifiers no system reads"
      ),
    }
  }
}
