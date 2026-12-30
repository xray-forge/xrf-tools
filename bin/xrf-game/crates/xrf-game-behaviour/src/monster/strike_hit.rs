use serde::Serialize;
use xrf_game_contract::{DamageTypeKind, DamageTypes, Hit, MovementHeading};
use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

/// Hit of a monster's body on its target.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct StrikeHit {
  /// Damage type of the hit.
  pub damage_type: DefinitionReference<DamageTypeKind>,
  /// Power of the hit before the target's protection; 1 is a creature's full health.
  #[field(min = 0)]
  pub power: f32,
  /// Impulse of the push, in newton-seconds.
  #[field(min = 0)]
  pub impulse: f32,
  /// Direction of the push from the monster's view: right, up and ahead. Its length has no effect.
  pub direction: Vec3,
}

impl StrikeHit {
  /// Creates the hit of `attacker`, facing `heading`, on `target` (`CBaseMonster::HitEntity`), or returns `None` when
  /// its type is none of `damage_types`, which a load refuses.
  pub(crate) fn create(
    &self,
    attacker: ObjectId,
    heading: MovementHeading,
    target: ObjectId,
    damage_types: &DamageTypes,
  ) -> Option<Hit> {
    Some(Hit {
      target,
      owner: attacker,
      weapon: None,
      bone: None,
      damage_type: damage_types.find(self.damage_type.get_name())?,
      power: self.power,
      armor_piercing: 0.0,
      direction: heading.get_rotation() * self.direction.normalize_or_zero(),
      impulse: self.impulse,
    })
  }
}
