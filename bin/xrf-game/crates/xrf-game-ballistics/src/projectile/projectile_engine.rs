use serde::Serialize;
use xrf_game_definition::Definition;

use crate::projectile::projectile_trail::ProjectileTrail;

/// Engine of a projectile, which burns from the throw on.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct ProjectileEngine {
  /// Time it burns.
  #[field(above = 0, max = 3600, unit = "seconds")]
  pub time: f32,
  /// Acceleration along the flight while it burns.
  #[field(above = 0, max = 10000, unit = "metres a second squared")]
  pub acceleration: f32,
  /// Acceleration upwards while it burns, against gravity.
  #[field(default = 0.0, min = 0, max = 10000, unit = "metres a second squared")]
  pub lift: f32,
  /// What the projectile takes with it while the engine burns; without it, nothing.
  pub trail: Option<ProjectileTrail>,
}
