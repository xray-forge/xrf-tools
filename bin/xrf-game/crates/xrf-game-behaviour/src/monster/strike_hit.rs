use serde::Serialize;
use xrf_game_contract::{Hit, HitKind, MovementHeading};
use xrf_game_definition::Definition;
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

/// What a monster's body does to the target it strikes.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct StrikeHit {
  /// How hard it wounds, 1 being all of a creature's health before what protects it.
  #[field(min = 0)]
  pub power: f32,
  /// How hard it pushes, in newton-seconds.
  #[field(min = 0)]
  pub impulse: f32,
  /// Which way it pushes, as the monster sees it: right, up and ahead. Its length does not count.
  pub direction: Vec3,
}

impl StrikeHit {
  /// Returns the hit `attacker`, facing `heading`, lands on `target` (`CBaseMonster::HitEntity`).
  pub(crate) fn create(&self, attacker: ObjectId, heading: MovementHeading, target: ObjectId) -> Hit {
    Hit {
      target,
      owner: attacker,
      weapon: None,
      bone: None,
      kind: HitKind::Wound,
      power: self.power,
      armor_piercing: 0.0,
      direction: heading.get_rotation() * self.direction.normalize_or_zero(),
      impulse: self.impulse,
    }
  }
}
