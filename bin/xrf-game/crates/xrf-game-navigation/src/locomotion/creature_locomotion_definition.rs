use xrf_game_definition::Definition;

use crate::locomotion::creature_locomotion_kind::CreatureLocomotionKind;

/// How fast creatures of a sort move and turn.
#[derive(Clone, Debug, Definition, PartialEq)]
#[definition(kind = CreatureLocomotionKind)]
pub struct CreatureLocomotionDefinition {
  /// How fast it walks.
  #[field(above = 0, unit = "metres a second")]
  pub walk_speed: f32,
  /// How fast it runs; without it, as it walks.
  #[field(above = 0, unit = "metres a second")]
  pub run_speed: Option<f32>,
  /// How fast it speeds up and slows down.
  #[field(default = 4.0, above = 0, unit = "metres a second each second")]
  pub acceleration: f32,
  /// How fast it turns.
  #[field(above = 0, unit = "radians a second")]
  pub turn_rate: f32,
}
