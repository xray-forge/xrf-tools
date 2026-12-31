use serde::Serialize;
use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::combat::hit::Hit;
use crate::definition::damage_type_kind::DamageTypeKind;
use crate::definition::damage_types::DamageTypes;
use crate::intent::movement_heading::MovementHeading;

/// Hit of a strike on its target, with a body or a weapon.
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
  /// Direction of the push from the striker's view: right, up and ahead. Its length has no effect.
  pub direction: Vec3,
}

impl StrikeHit {
  /// Creates the hit of `striker`, facing `heading`, on `target` (`CBaseMonster::HitEntity`), without a weapon or a
  /// bone. `None` when its type is none of `damage_types`, which a load refuses.
  pub fn create(
    &self,
    striker: ObjectId,
    heading: MovementHeading,
    target: ObjectId,
    damage_types: &DamageTypes,
  ) -> Option<Hit> {
    Some(Hit {
      target,
      owner: striker,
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
