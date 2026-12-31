use std::fmt;

/// Reason a hit is refused. A refused hit changes nothing.
#[derive(Clone, Debug, PartialEq)]
pub enum GameHitError {
  /// Object that is no living online creature with a health.
  NoCreature { creature: u64 },
  /// Attacker that is no object.
  NoAttacker { attacker: u64 },
  /// Damage type that no definition declares.
  NoDamageType { damage_type: String },
  /// Bone that the creature's body lacks.
  NoBone { creature: u64, bone: String },
  /// Creature without a body now, so its bones are unknown.
  NoBody { creature: u64 },
  /// Power that is not above 0, or piercing below it.
  BadStrength { power: f32, armor_piercing: f32 },
}

impl fmt::Display for GameHitError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::NoCreature { creature } => write!(formatter, "object {creature} is no living online creature to hit"),
      Self::NoAttacker { attacker } => write!(formatter, "no object {attacker} is there to hit with"),
      Self::NoDamageType { damage_type } => write!(formatter, "no damage type is named '{damage_type}'"),
      Self::NoBone { creature, bone } => write!(formatter, "the body of object {creature} has no bone '{bone}'"),
      Self::NoBody { creature } => write!(
        formatter,
        "object {creature} has no body now, so its bones are unknown: leave the bone out"
      ),
      Self::BadStrength { power, armor_piercing } => write!(
        formatter,
        "a hit needs a power above 0 and a piercing of at least 0, not {power} and {armor_piercing}"
      ),
    }
  }
}
