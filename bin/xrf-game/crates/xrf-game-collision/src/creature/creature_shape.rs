use serde::Serialize;
use xrf_physics::{CharacterControllerSettings, ObstacleId, ObstacleShape};

/// The form a creature section's body takes in the physics world: a capsule standing on its feet, its mass, and how
/// easily blows knock it down.
#[derive(Clone, Debug, Serialize)]
pub struct CreatureShape {
  /// It as others meet it.
  pub obstacle: ObstacleShape,
  /// Feet to top of head, in metres.
  pub height: f32,
  pub radius: f32,
  /// Kilograms (`ph_mass`).
  pub mass: f32,
  /// Least speed in m/s a blast must give it to knock it down (`knockdown_speed`).
  pub knockdown_speed: f32,
  /// Times as hard as it struck the hit that killed it moves its body (`ph_skel_fatal_impulse_factor`).
  pub fatal_factor: f32,
}

impl CreatureShape {
  /// The speed for a section naming none: what the weaker hand grenade gives a man 5 m away.
  pub const KNOCKDOWN_SPEED: f32 = 0.8;

  /// The factor for a section naming none, as every shipped creature has it but the largest.
  pub const FATAL_FACTOR: f32 = 6.0;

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
