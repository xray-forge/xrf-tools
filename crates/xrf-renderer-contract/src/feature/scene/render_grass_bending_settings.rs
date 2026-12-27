use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Grass bent aside and down by the camera and by the host's benders (`RenderGrassBender`), by their height over the
/// ground.
///
/// It follows the interactive grass of Screen Space Shaders (`ssfx_grass_interactive`, `ssfx_int_grass_params_1`). The
/// host has its own setting for the benders it gives.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderGrassBendingSettings {
  /// Whether the camera, creatures and shots bend the grass.
  pub is_enabled: bool,
  /// Whether the camera bends the grass around it, as the player does (`ssfx_grass_interactive.x`).
  pub is_camera_bending: bool,
  /// Bending radius in metres, around the camera and any bender without its own reach (`ssfx_int_grass_params_1.x`).
  #[setting(min = 0, max = 5)]
  pub radius: f32,
  /// Strength at which grass is pushed aside (`ssfx_int_grass_params_1.y`).
  #[setting(min = 0, max = 5)]
  pub horizontal: f32,
  /// Strength at which grass is pushed down (`ssfx_int_grass_params_1.z`).
  #[setting(min = 0, max = 5)]
  pub vertical: f32,
}

impl Default for RenderGrassBendingSettings {
  /// Returns the extended engine's shipped `user.ltx`: on, with the player bending the grass at full strength.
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
