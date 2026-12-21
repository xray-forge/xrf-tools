use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Grass bent aside by what moves through it, as Screen Space Shaders' interactive grass bends it
/// (`ssfx_grass_interactive`, `ssfx_int_grass_params_1`): the camera, as the player, and the host's benders, each
/// pushing the tufts about it aside and down by their height over the ground. Which benders a host gives is the host's
/// own setting.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderGrassBendingSettings {
  pub is_enabled: bool,
  /// Whether the camera bends the grass about it, as the player does (`ssfx_grass_interactive.x`).
  pub is_camera_bending: bool,
  /// Metres about the camera, and about a bender of no reach of its own, the grass bends to
  /// (`ssfx_int_grass_params_1.x`).
  #[setting(min = 0, max = 5)]
  pub radius: f32,
  /// How far a bend pushes a tuft aside, and how far down (`ssfx_int_grass_params_1.y`, `.z`).
  #[setting(min = 0, max = 5)]
  pub horizontal: f32,
  #[setting(min = 0, max = 5)]
  pub vertical: f32,
}

impl Default for RenderGrassBendingSettings {
  /// The extended engine's shipped `user.ltx`: on, the player bending, at the shader's own strengths.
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
