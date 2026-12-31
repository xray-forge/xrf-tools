use std::fmt::{self, Display, Formatter};

use xrf_game_objects::{EntityName, ObjectId};
use xrf_game_serialization::StateSerialize;

/// What sent a bullet flying. Its definition names the damage type of the bullet's hits.
#[derive(Clone, Debug, Eq, PartialEq, StateSerialize)]
pub enum BulletSource {
  /// Round of a weapon.
  #[state(tag = 0)]
  Round {
    #[state(required)]
    weapon: ObjectId,
    /// Entity of the round's box.
    #[state(required)]
    ammo: EntityName,
  },
  /// Fragment of an explosion.
  #[state(tag = 1)]
  Fragment {
    /// Entity that exploded.
    #[state(required)]
    entity: EntityName,
  },
}

impl BulletSource {
  /// Returns the weapon that fired it, or `None` for a fragment.
  pub const fn get_weapon(&self) -> Option<ObjectId> {
    match self {
      Self::Round { weapon, .. } => Some(*weapon),
      Self::Fragment { .. } => None,
    }
  }
}

impl Display for BulletSource {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    match self {
      Self::Round { weapon, .. } => write!(formatter, "weapon {weapon}"),
      Self::Fragment { entity } => write!(formatter, "the explosion of {entity}"),
    }
  }
}
