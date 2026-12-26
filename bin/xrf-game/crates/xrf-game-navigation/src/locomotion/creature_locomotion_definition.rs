use xrf_game_definition::Definition;

use crate::locomotion::creature_locomotion_kind::CreatureLocomotionKind;

/// Speeds at which creatures of a sort move and turn.
#[derive(Clone, Debug, Definition, PartialEq)]
#[definition(kind = CreatureLocomotionKind)]
pub struct CreatureLocomotionDefinition {
  /// Walking speed.
  #[field(above = 0, unit = "metres a second")]
  pub walk_speed: f32,
  /// Running speed; the walking speed by default.
  #[field(above = 0, unit = "metres a second")]
  pub run_speed: Option<f32>,
  /// Rate of speeding up and slowing down.
  #[field(default = 4.0, above = 0, unit = "metres a second each second")]
  pub acceleration: f32,
  /// Turning speed.
  #[field(above = 0, unit = "radians a second")]
  pub turn_rate: f32,
}
