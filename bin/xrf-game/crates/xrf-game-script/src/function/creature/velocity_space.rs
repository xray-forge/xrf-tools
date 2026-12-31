use xrf_game_contract::MovementHeading;
use xrf_game_definition::DefinitionChoice;
use xrf_math::glam::Vec3;

/// Axes that a velocity is given in.
#[derive(Clone, Copy, Debug, Default, DefinitionChoice, Eq, PartialEq)]
pub enum VelocitySpace {
  /// Axes of the world.
  #[default]
  World,
  /// Right of the creature, up and ahead of it, by its facing without the pitch.
  Local,
}

impl VelocitySpace {
  /// Returns `velocity` in world axes, for a creature of `heading`.
  pub(crate) fn to_world(self, velocity: Vec3, heading: MovementHeading) -> Vec3 {
    match self {
      Self::World => velocity,
      Self::Local => heading.turn_level(velocity),
    }
  }
}
