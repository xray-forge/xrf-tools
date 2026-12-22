use oxijolt::ExtendedUpdateSettings;

use crate::obstacle::obstacle_id::ObstacleId;

/// Character controller data kept beside the engine character: its update settings, its base capsule radius, its
/// height as last shaped and the obstacle it passes through.
#[derive(Clone, Copy, Debug)]
pub(crate) struct CharacterControllerEntry {
  pub update: ExtendedUpdateSettings,
  pub radius: f32,
  pub height: f32,
  pub own_obstacle: Option<ObstacleId>,
}
