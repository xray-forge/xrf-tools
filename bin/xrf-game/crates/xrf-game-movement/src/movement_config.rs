use serde::Serialize;

use crate::collision::collision_materials::CollisionMaterials;
use crate::mode::movement_modes::MovementModes;

/// Movement settings read from the tree once: those of each mode, and the effects of game materials on a crashing
/// actor.
///
/// A material missing from `materials` acts as [`CollisionMaterial::UNKNOWN`](crate::CollisionMaterial::UNKNOWN).
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct MovementConfig {
  pub modes: MovementModes,
  pub materials: CollisionMaterials,
}
