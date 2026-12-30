use serde::Serialize;
use xrf_error::XrfResult;
use xrf_game_contract::DamageTypeKind;
use xrf_game_definition::DefinitionReference;
use xrf_math::glam::{Quat, Vec3};
use xrf_physics::{CharacterControllerSettings, ObstacleId, ObstaclePart, ObstacleShape};

use crate::creature::creature_body_definition::CreatureBodyDefinition;

/// Form of a creature's body in the physics world: a capsule, its mass, and what blows and landings do to it.
#[derive(Clone, Debug, Serialize)]
pub struct CreatureShape {
  /// Shape others collide with.
  pub obstacle: ObstacleShape,
  /// Feet to top of head, in metres.
  pub height: f32,
  pub radius: f32,
  /// Kilograms.
  pub mass: f32,
  /// Least speed in m/s a blast must give the body to knock it down.
  pub knockdown_speed: f32,
  /// Factor on the impulse of the hit that kills the creature.
  pub fatal_factor: f32,
  /// Damage type of a landing too hard for the body.
  pub crash_damage_type: Option<DefinitionReference<DamageTypeKind>>,
  /// Damage type of such a landing on ground that hurts by itself.
  pub injurious_crash_damage_type: Option<DefinitionReference<DamageTypeKind>>,
}

impl CreatureShape {
  /// Knockdown speed of a creature without a body: the speed the weaker hand grenade gives a man 5 m away.
  pub const KNOCKDOWN_SPEED: f32 = 0.8;

  /// Fatal factor of a creature without a body, the value of every shipped body but the largest.
  pub const FATAL_FACTOR: f32 = 6.0;

  /// Least height in metres of the cylinder between the capsule's caps, as in `CPHSimpleCharacter::Create`.
  const LEAST_CYLINDER: f32 = 0.01;

  /// Creates the form of `body`.
  ///
  /// # Errors
  ///
  /// Returns an error when the physics makes no shape of it.
  pub(crate) fn of_body(body: &CreatureBodyDefinition) -> XrfResult<Self> {
    Ok(Self {
      obstacle: ObstacleShape::new(&[Self::create_capsule(body)])?,
      height: body.height.max(2.0 * body.radius + Self::LEAST_CYLINDER),
      radius: body.radius,
      mass: body.mass,
      knockdown_speed: body.knockdown_speed,
      fatal_factor: body.killing_impulse_factor,
      crash_damage_type: body.crash_damage_type.clone(),
      injurious_crash_damage_type: body
        .injurious_crash_damage_type
        .as_ref()
        .or(body.crash_damage_type.as_ref())
        .cloned(),
    })
  }

  /// Creates the upright capsule of `body` over a creature's feet, sized from a box as `CPHSimpleCharacter::Create`
  /// does.
  pub(crate) fn create_capsule(body: &CreatureBodyDefinition) -> ObstaclePart {
    let half_height: f32 = body.height / 2.0;

    ObstaclePart::Capsule {
      center: Vec3::Y * body.center_height.unwrap_or(half_height),
      rotation: Quat::IDENTITY,
      half_height: (half_height - body.radius).max(Self::LEAST_CYLINDER / 2.0),
      radius: body.radius,
    }
  }

  /// Returns the character settings a creature of this form moves with, passing through `own_obstacle`, its own
  /// obstacle.
  ///
  /// Slope and step limits are the actor's.
  pub fn to_character(&self, own_obstacle: Option<ObstacleId>) -> CharacterControllerSettings {
    CharacterControllerSettings {
      height: self.height,
      radius: self.radius,
      mass: self.mass,
      own_obstacle,
      ..CharacterControllerSettings::default()
    }
  }
}
