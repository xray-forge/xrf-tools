use serde::{Deserialize, Serialize};
use xrf_renderer_derive::RenderSettingSchema;

/// Grass bent aside by what moves through it, as Screen Space Shaders' interactive grass bends it
/// (`ssfx_grass_interactive`, `ssfx_int_grass_params_1`): the camera, as the player, and the host's benders, each
/// pushing the tufts about it aside and down by their height over the ground.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, RenderSettingSchema, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderGrassBendingSettings {
  pub is_enabled: bool,
  /// Whether the camera bends the grass about it, as the player does (`ssfx_grass_interactive.x`).
  pub is_camera_bending: bool,
  /// How many of the host's benders bend the grass at once (`ssfx_grass_interactive.y`).
  // The engine console's bounds, its shader's sixteen slots less the player's.
  #[setting(min = 1, max = 15)]
  pub benders: u32,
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
  /// Anomaly's `user.ltx`: on, the player and eight benders, at the shader's own strengths.
  fn default() -> Self {
    Self {
      is_enabled: true,
      is_camera_bending: true,
      benders: 8,
      radius: 1.0,
      horizontal: 1.0,
      vertical: 1.0,
    }
  }
}
