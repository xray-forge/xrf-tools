use std::fmt;

/// Reason a change of a creature's effects or attributes is refused. A refused change changes nothing.
#[derive(Clone, Debug, PartialEq)]
pub enum GameEffectError {
  /// Object that is no living creature online.
  NoCreature { creature: u64 },
  /// Name that no effect of the game has, with the reason, which names the closest one.
  UnknownEffect { reason: String },
  /// Name that no attribute of the game has, with the reason, which names the closest one.
  UnknownAttribute { reason: String },
  /// Attribute that no creature's row keeps: a rate or a factor from the configs, or a value of another system.
  NotStored { attribute: String },
  /// Value that is no number.
  NotFinite { value: f32 },
}

impl fmt::Display for GameEffectError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::NoCreature { creature } => write!(formatter, "object {creature} is no living creature online"),
      Self::UnknownEffect { reason } | Self::UnknownAttribute { reason } => reason.fmt(formatter),
      Self::NotStored { attribute } => write!(formatter, "'{attribute}' has no stored value to set"),
      Self::NotFinite { value } => write!(formatter, "{value} is no value of an attribute"),
    }
  }
}
