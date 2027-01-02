use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Grass bent aside and down by the camera and by the host's benders (`RenderGrassBender`), by their height over the
/// ground.
///
/// The host has its own setting for the benders it gives.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderGrassBendingSettings {
  /// Whether the camera, creatures and shots bend the grass.
  pub is_enabled: bool,
  /// Whether the camera bends the grass around it, as the player does.
  pub is_camera_bending: bool,
  /// Bending radius in metres, around the camera and any bender without its own reach.
  #[setting(min = 0, max = 5)]
  pub radius: f32,
  /// Strength at which grass is pushed aside.
  #[setting(min = 0, max = 5)]
  pub horizontal: f32,
  /// Strength at which grass is pushed down.
  #[setting(min = 0, max = 5)]
  pub vertical: f32,
}

impl Default for RenderGrassBendingSettings {
  /// Returns bending switched on, with the camera bending the grass at full strength.
  fn default() -> Self {
    Self {
      is_enabled: true,
      is_camera_bending: true,
      radius: 1.0,
      horizontal: 1.0,
      vertical: 1.0,
    }
  }
}
