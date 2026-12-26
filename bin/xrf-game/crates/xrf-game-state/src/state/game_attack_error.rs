use std::fmt;

/// Reason an attack order is refused. A refused order changes nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameAttackError {
  /// Attacker is not an online creature.
  NoAttacker { attacker: u64 },
  /// Target is not a creature.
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
