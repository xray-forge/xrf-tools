use serde::{Deserialize, Serialize};
use xrf_renderer_contract::RenderGrassBender;

/// What of a host's creatures and shots bends the grass, as monolith's `IGame_Persistent` grass benders pick them
/// (`ssfx_grass_interactive`, `ssfx_int_grass_params_2`). How the grass bends, and whether at all, is the view's
/// (`RenderGrassBendingSettings`).
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorldGrassSettings {
  /// How many creatures and shots bend the grass at once (`ssfx_grass_interactive.y`), from 1 to
  /// [`RenderGrassBender::LIMIT`].
  pub benders: u32,
  /// Metres across the ground from the camera past which a creature or a shot bends nothing
  /// (`ssfx_grass_interactive.z`, the square of it), up to [`Self::MAX_DISTANCE`].
  pub distance: f32,
  /// How hard a shot bends the grass ahead of its muzzle, from 0 to 1, and over how many metres, up to
  /// [`Self::MAX_SHOT_RADIUS`] (`ssfx_int_grass_params_2.z`, `.w`).
  pub shot_strength: f32,
  pub shot_radius: f32,
}

impl WorldGrassSettings {
  /// The engine console's bound on the distance, 5,000 square metres.
  pub const MAX_DISTANCE: f32 = 70.7;

  pub const MAX_SHOT_RADIUS: f32 = 5.0;

  /// Clamps every setting to its bounds.
  pub fn hold_to_bounds(&mut self) {
    self.benders = self.benders.clamp(1, RenderGrassBender::LIMIT as u32);
    self.distance = Self::clamp(self.distance, Self::MAX_DISTANCE);
    self.shot_strength = Self::clamp(self.shot_strength, 1.0);
    self.shot_radius = Self::clamp(self.shot_radius, Self::MAX_SHOT_RADIUS);
  }

  /// `value` from nought to `max`, nought where it is no number.
  fn clamp(value: f32, max: f32) -> f32 {
    if value.is_nan() { 0.0 } else { value.clamp(0.0, max) }
  }
}

impl Default for WorldGrassSettings {
  /// Anomaly's `user.ltx`: eight benders to 2,000 square metres, shots at 0.3 over two metres.
  fn default() -> Self {
    Self {
      benders: 8,
      distance: 2000.0_f32.sqrt(),
      shot_strength: 0.3,
      shot_radius: 2.0,
    }
  }
}
