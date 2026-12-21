use serde::{Deserialize, Serialize};
use xrf_renderer_contract::RenderGrassBender;
use xrf_setting_schema::SettingSchema;

/// What of a host's creatures and shots bends the grass, as the extended engine's `IGame_Persistent` grass benders pick
/// them (`ssfx_grass_interactive`, `ssfx_int_grass_params_2`). How the grass bends, and whether at all, is the view's
/// (`RenderGrassBendingSettings`).
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct WorldGrassSettings {
  /// How many creatures and shots bend the grass at once (`ssfx_grass_interactive.y`), from 1 to
  /// [`RenderGrassBender::LIMIT`].
  #[setting(min = 1, max = RenderGrassBender::LIMIT)]
  pub benders: u32,
  /// Metres across the ground from the camera past which a creature or a shot bends nothing
  /// (`ssfx_grass_interactive.z`, the square of it), up to [`Self::MAX_DISTANCE`].
  #[setting(min = 0, max = Self::MAX_DISTANCE)]
  pub distance: f32,
  /// How hard a shot bends the grass ahead of its muzzle, from 0 to 1, and over how many metres, up to
  /// [`Self::MAX_SHOT_RADIUS`] (`ssfx_int_grass_params_2.z`, `.w`).
  #[setting(min = 0, max = 1)]
  pub shot_strength: f32,
  #[setting(min = 0, max = Self::MAX_SHOT_RADIUS)]
  pub shot_radius: f32,
}

impl WorldGrassSettings {
  /// The engine console's bound on the distance, 5,000 square metres.
  pub const MAX_DISTANCE: f32 = 70.7;

  pub const MAX_SHOT_RADIUS: f32 = 5.0;
}

impl Default for WorldGrassSettings {
  /// The extended tree's `user.ltx`: eight benders to 2,000 square metres, shots at 0.3 over two metres.
  fn default() -> Self {
    Self {
      benders: 8,
      distance: 2000.0_f32.sqrt(),
      shot_strength: 0.3,
      shot_radius: 2.0,
    }
  }
}
