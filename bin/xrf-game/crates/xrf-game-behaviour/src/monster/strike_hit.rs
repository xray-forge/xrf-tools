use serde::Serialize;
use xrf_game_contract::{Hit, HitKind, MovementHeading};
use xrf_game_definition::Definition;
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

/// Hit of a monster's body on its target.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct StrikeHit {
  /// Power of the wound before the target's protection; 1 is a creature's full health.
  #[field(min = 0)]
  pub power: f32,
  /// Impulse of the push, in newton-seconds.
  #[field(min = 0)]
  pub impulse: f32,
  /// Direction of the push from the monster's view: right, up and ahead. Its length has no effect.
  pub direction: Vec3,
}

impl StrikeHit {
  /// Creates the hit of `attacker`, facing `heading`, on `target` (`CBaseMonster::HitEntity`).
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
