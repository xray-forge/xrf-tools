use serde::{Deserialize, Serialize};
use xrf_renderer_contract::RenderGrassBender;
use xrf_setting_schema::SettingSchema;

/// Choice of a host's creatures and shots that bend the grass, picked as the extended engine's `IGame_Persistent` grass
/// benders are (`ssfx_grass_interactive`, `ssfx_int_grass_params_2`).
///
/// The bending itself is set per view by `RenderGrassBendingSettings`.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct WorldGrassSettings {
  /// Most creatures and shots that bend the grass at once (`ssfx_grass_interactive.y`).
  #[setting(min = 1, max = RenderGrassBender::LIMIT)]
  pub benders: u32,
  /// Ground distance from the camera, in metres, beyond which nothing bends the grass (the square root of
  /// `ssfx_grass_interactive.z`).
  #[setting(min = 0, max = Self::MAX_DISTANCE)]
  pub distance: f32,
  /// Strength at which a shot pushes the grass ahead of its muzzle (`ssfx_int_grass_params_2.z`).
  #[setting(min = 0, max = 1)]
  pub shot_strength: f32,
  /// Radius of the grass a shot pushes, in metres (`ssfx_int_grass_params_2.w`).
  #[setting(min = 0, max = Self::MAX_SHOT_RADIUS)]
  pub shot_radius: f32,
}

impl WorldGrassSettings {
  /// Largest distance in metres, from the engine console's bound of 5,000 square metres.
  pub const MAX_DISTANCE: f32 = 70.7;

  pub const MAX_SHOT_RADIUS: f32 = 5.0;
}

impl Default for WorldGrassSettings {
  /// Returns the values of the extended tree's `user.ltx`: eight benders to 2,000 square metres, shots at 0.3 over two
  /// metres.
  fn default() -> Self {
    Self {
      benders: 8,
      distance: 2000.0_f32.sqrt(),
      shot_strength: 0.3,
      shot_radius: 2.0,
    }
  }
}
