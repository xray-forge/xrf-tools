use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

use crate::feature::scene::render_foliage_mode::RenderFoliageMode;

/// Wind motion of trees and grass, and the sunlight on their leaves.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderFoliageSettings {
  /// Motion of trees and grass in the wind, either X-Ray's sway or a flow field that drifts with the wind.
  pub mode: RenderFoliageMode,
  /// Lowest wind the foliage moves at, as a share of the strongest wind.
  #[setting(min = 0, max = 1)]
  pub min_speed: f32,
  /// Drift speed of the grass's flow field.
  #[setting(min = 0, max = 20)]
  pub grass_speed: f32,
  /// Strength at which the flow field tosses the grass.
  #[setting(min = 0, max = 5)]
  pub grass_turbulence: f32,
  /// Distance the wind pushes the grass downwind.
  #[setting(min = 0, max = 5)]
  pub grass_push: f32,
  /// Height gusts lift the grass by.
  #[setting(min = 0, max = 5)]
  pub grass_wave: f32,
  /// Strength of gusts that travel with the wind, calming and driving the foliage and tilting the grass; 0 for none.
  #[setting(min = 0, max = 5)]
  pub gusts: f32,
  /// Distance between two gusts, in metres.
  #[setting(min = 4, max = 100)]
  pub gust_spacing: f32,
  /// Drift speed of the branches' flow field.
  #[setting(min = 0, max = 20)]
  pub trees_speed: f32,
  /// Swing speed of the trunks.
  #[setting(min = 0, max = 5)]
  pub trees_trunk: f32,
  /// Distance the trunks swing.
  #[setting(min = 0, max = 5)]
  pub trees_bend: f32,
  /// Strength of sunlight that shines through leaves and grass from behind; only the flow-field mode draws it. The most
  /// passes all the light that a leaf's lit side leaves.
  #[setting(min = 0, max = 1.5)]
  pub sss_intensity: f32,
  /// Share of the sun's colour kept by the light that shines through leaves and grass; 0 leaves it grey.
  #[setting(min = 0, max = 1)]
  pub sss_color: f32,
  /// Share of the sunlight that swaying trees, trunks and leaves alike, block for what stands behind them.
  #[setting(min = 0, max = 1)]
  pub shadow_strength: f32,
}

impl Default for RenderFoliageSettings {
  /// Returns the engine's motion, with the flow field at its designed strengths.
  fn default() -> Self {
    Self {
      mode: RenderFoliageMode::Sway,
      min_speed: 0.1,
      grass_speed: 9.5,
      grass_turbulence: 1.4,
      grass_push: 1.5,
      grass_wave: 0.4,
      gusts: 0.0,
      gust_spacing: 24.0,
      trees_speed: 11.0,
      trees_trunk: 0.15,
      trees_bend: 0.5,
      sss_intensity: 0.6,
      sss_color: 0.75,
      shadow_strength: 0.85,
    }
  }
}

impl RenderFoliageSettings {
  pub fn is_flow_field(&self) -> bool {
    self.mode == RenderFoliageMode::FlowField
  }

  /// Returns the share of the sun that swaying trees block, from 0 to 1; NaN gives 1.
  pub fn get_shadow_strength(&self) -> f32 {
    if self.shadow_strength.is_nan() {
      1.0
    } else {
      self.shadow_strength.clamp(0.0, 1.0)
    }
  }
}
