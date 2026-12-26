use oxijolt::ExtendedUpdateSettings;

use crate::obstacle::obstacle_id::ObstacleId;

/// Character controller data kept beside the engine character. The radius is the capsule's base radius, the height the
/// last one it was shaped to, and the obstacle the one it passes through.
#[derive(Clone, Copy, Debug)]
pub(crate) struct CharacterControllerEntry {
  pub update: ExtendedUpdateSettings,
  pub radius: f32,
  pub height: f32,
  pub own_obstacle: Option<ObstacleId>,
}
