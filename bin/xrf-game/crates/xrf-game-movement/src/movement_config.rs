use serde::Serialize;

use crate::collision::collision_materials::CollisionMaterials;
use crate::mode::movement_modes::MovementModes;

/// How movers move, read from the tree once: each mode's settings (walking's from `[actor]`) and what the game
/// materials do to a walking actor crashing on them, every material `CollisionMaterial::UNKNOWN` without them.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct MovementConfig {
  pub modes: MovementModes,
  pub materials: CollisionMaterials,
}
