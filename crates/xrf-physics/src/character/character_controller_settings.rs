use serde::Serialize;

use crate::obstacle::obstacle_id::ObstacleId;

/// Shape and movement limits of a character's upright capsule.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct CharacterControllerSettings {
  /// Feet to top of head, in metres.
  pub height: f32,
  pub radius: f32,
  /// Mass in kilograms.
  pub mass: f32,
  /// Steepest walkable slope in degrees; the character slides off steeper ground.
  pub max_slope_degrees: f32,
  /// Step-up height in metres. The round capsule bottom adds about 0.25 m, so the character climbs ledges up to this
  /// plus 0.25.
  pub step_up: f32,
  /// The obstacle others meet the same body as, which it passes through; `None` for a body that stands as none. A body
  /// of one running world, so it is never serialized.
  #[serde(skip)]
  pub own_obstacle: Option<ObstacleId>,
}

impl Default for CharacterControllerSettings {
  /// X-Ray's standing actor from the extended tree's `[actor]` `ph_box0` and `ph_mass`, with the 45° slope limit of
  /// `PHSimpleCharacter.cpp`. The 0.3 m step-up climbs 0.55 m ledges, close to X-Ray's 0.5 m `CLAMB_DISTANCE`.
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
