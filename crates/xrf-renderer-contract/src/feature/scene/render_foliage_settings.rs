use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

use crate::feature::scene::render_foliage_mode::RenderFoliageMode;

/// How trees and grass move in the wind, the flow-field motion's strengths, and what sunlight does at their leaves.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderFoliageSettings {
  // The engine console's bounds.
  pub mode: RenderFoliageMode,
  /// The least share of the strongest wind the foliage moves at, from nothing to one.
  #[setting(min = 0, max = 1)]
  pub min_speed: f32,
  /// How fast the grass's flow field drifts, how far it tosses the tufts, how far the wind pushes them downwind, and
  /// how much its gusts lift them.
  #[setting(min = 0, max = 20)]
  pub grass_speed: f32,
  #[setting(min = 0, max = 5)]
  pub grass_turbulence: f32,
  #[setting(min = 0, max = 5)]
  pub grass_push: f32,
  #[setting(min = 0, max = 5)]
  pub grass_wave: f32,
  /// How far gusts travelling with the wind calm and drive what it moves, and tilt the grass, none at nothing; and how
  /// many metres apart they stand.
  #[setting(min = 0, max = 5)]
  pub gusts: f32,
  #[setting(min = 4, max = 100)]
  pub gust_spacing: f32,
  /// How fast the branches' flow field drifts, how fast the trunks swing, and how far.
  #[setting(min = 0, max = 20)]
  pub trees_speed: f32,
  #[setting(min = 0, max = 5)]
  pub trees_trunk: f32,
  #[setting(min = 0, max = 5)]
  pub trees_bend: f32,
  /// How much sunlight leaves and grass pass through from behind, and how much of the sun's colour that light keeps.
  #[setting(min = 0, max = 5)]
  pub sss_intensity: f32,
  #[setting(min = 0, max = 1)]
  pub sss_color: f32,
  /// The share of the sun the trees' leaves take from what stands behind them, from nothing to all of it.
  #[setting(min = 0, max = 1)]
  pub shadow_strength: f32,
}

impl Default for RenderFoliageSettings {
  /// The engine's own motion, with the flow-field motion's designed strengths.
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
      shadow_strength: 0.8,
    }
  }
}

impl RenderFoliageSettings {
  pub fn is_flow_field(&self) -> bool {
    self.mode == RenderFoliageMode::FlowField
  }

  /// The share of the sun the leaves take: within nothing and all of it, all of it for a value that is no number.
  pub fn get_shadow_strength(&self) -> f32 {
    if self.shadow_strength.is_nan() {
      1.0
    } else {
      self.shadow_strength.clamp(0.0, 1.0)
    }
  }
}
