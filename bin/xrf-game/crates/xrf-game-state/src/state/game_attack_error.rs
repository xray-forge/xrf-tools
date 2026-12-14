use std::fmt;

/// Reason an attack order is refused, changing nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameAttackError {
  /// The attacker is no online creature.
  NoAttacker { attacker: u64 },
  /// The target is no creature.
  NoTarget { target: u64 },
}

impl fmt::Display for GameAttackError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::NoAttacker { attacker } => write!(formatter, "object {attacker} is no online creature to attack with"),
      Self::NoTarget { target } => write!(formatter, "object {target} is no creature to attack"),
    }
  }
}
