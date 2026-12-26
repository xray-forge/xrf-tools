use serde::Serialize;

use crate::obstacle::obstacle_id::ObstacleId;

/// Shape and movement limits of a character's upright capsule.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct CharacterControllerSettings {
  /// Distance from the feet to the top of the head, in metres.
  pub height: f32,
  pub radius: f32,
  /// Mass in kilograms.
  pub mass: f32,
  /// Steepest walkable slope in degrees; the character slides off steeper ground.
  pub max_slope_degrees: f32,
  /// Step-up height in metres. The round capsule bottom adds about 0.25 m to the ledges the character climbs.
  pub step_up: f32,
  /// Obstacle that is this character's own body for others, which it passes through; `None` when it has none. The id is
  /// valid only in one running world, so it is not serialized.
  #[serde(skip)]
  pub own_obstacle: Option<ObstacleId>,
}

impl Default for CharacterControllerSettings {
  /// Returns X-Ray's standing actor from the extended tree's `[actor]` `ph_box0` and `ph_mass`, with the 45° slope
  /// limit of `PHSimpleCharacter.cpp`. The 0.3 m step-up climbs 0.55 m ledges, close to X-Ray's 0.5 m `CLAMB_DISTANCE`.
  fn default() -> Self {
    Self {
      height: 1.8,
      radius: 0.3,
      mass: 94.0,
      max_slope_degrees: 45.0,
      step_up: 0.3,
      own_obstacle: None,
    }
  }
}
