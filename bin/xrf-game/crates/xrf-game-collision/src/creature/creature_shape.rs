use serde::Serialize;
use xrf_error::XrfResult;
use xrf_math::glam::{Quat, Vec3};
use xrf_physics::{CharacterControllerSettings, ObstacleId, ObstaclePart, ObstacleShape};

use crate::creature::creature_body_definition::CreatureBodyDefinition;

/// The form a creature's body takes in the physics world: a capsule, its mass, and how easily blows knock it down.
#[derive(Clone, Debug, Serialize)]
pub struct CreatureShape {
  /// It as others meet it.
  pub obstacle: ObstacleShape,
  /// Feet to top of head, in metres.
  pub height: f32,
  pub radius: f32,
  /// Kilograms.
  pub mass: f32,
  /// Least speed in m/s a blast must give it to knock it down.
  pub knockdown_speed: f32,
  /// Times as hard as it struck the hit that killed it moves its body.
  pub fatal_factor: f32,
}

impl CreatureShape {
  /// The speed for a creature of no body: what the weaker hand grenade gives a man 5 m away.
  pub const KNOCKDOWN_SPEED: f32 = 0.8;

  /// The factor for a creature of no body, as every shipped one has it but the largest.
  pub const FATAL_FACTOR: f32 = 6.0;

  /// Least cylinder between the capsule's caps, as `CPHSimpleCharacter::Create` keeps 0.01 m of one.
  const LEAST_CYLINDER: f32 = 0.01;

  /// Makes the form `body` stands in.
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
    })
  }

  /// The upright capsule of `body` over a creature's feet, as `CPHSimpleCharacter::Create` sizes one from a box.
  pub(crate) fn create_capsule(body: &CreatureBodyDefinition) -> ObstaclePart {
    let half_height: f32 = body.height / 2.0;

    ObstaclePart::Capsule {
      center: Vec3::Y * body.center_height.unwrap_or(half_height),
      rotation: Quat::IDENTITY,
      half_height: (half_height - body.radius).max(Self::LEAST_CYLINDER / 2.0),
      radius: body.radius,
    }
  }

  /// Returns the character a creature of the form moves as in the physics world, passing through `own_obstacle`, the
  /// obstacle it stands as; its slopes and steps are the actor's.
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
