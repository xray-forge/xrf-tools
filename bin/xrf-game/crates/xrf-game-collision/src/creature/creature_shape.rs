use xrf_physics::{CharacterControllerSettings, ObstacleId, ObstacleShape};

/// The form a creature section's body takes in the physics world: a capsule standing on its feet, and its mass.
#[derive(Clone, Debug)]
pub struct CreatureShape {
  /// It as others meet it.
  pub obstacle: ObstacleShape,
  /// Feet to top of head, in metres.
  pub height: f32,
  pub radius: f32,
  /// Kilograms (`ph_mass`).
  pub mass: f32,
}

impl CreatureShape {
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
