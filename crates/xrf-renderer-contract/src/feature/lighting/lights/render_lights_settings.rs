use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

use crate::feature::lighting::lights::render_light_shadow_filter::RenderLightShadowFilter;
use crate::feature::lighting::model::render_light_falloff::RenderLightFalloff;
use crate::feature::weather::render_light_shafts::RenderLightShafts;

/// Settings of the level's local lights, which are binned into clusters of the view and drawn in one pass after the
/// sun.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderLightsSettings {
  pub is_enabled: bool,
  /// Whether the level file's own lights are drawn too; the engine draws them only with `r2_allow_r1_lights`.
  pub is_level_lights: bool,
  /// Whether lights that cast shadows in the engine cast them here.
  pub is_shadowed: bool,
  pub shadow_filter: RenderLightShadowFilter,
  /// Whether shadowed lights draw light shafts (`r2_volumetric_lights`).
  pub is_volumetric: bool,
  /// Shadowed lights that draw shafts.
  pub shafts: RenderLightShafts,
  /// Strength of every lamp's shafts, in both volumetric modes; 1 is the game's.
  #[setting(min = 0, max = 4)]
  pub shaft_strength: f32,
  /// Falloff of lamps at the anchored light level only (`RenderViewOptions::is_falloff_inverse_square`).
  pub falloff: RenderLightFalloff,
}

impl Default for RenderLightsSettings {
  /// Returns the engine's lights: every spawned one with its shafts, and none of the level file's.
  fn default() -> Self {
    Self {
      is_enabled: true,
      is_level_lights: false,
      is_shadowed: true,
      shadow_filter: RenderLightShadowFilter::Engine,
      is_volumetric: true,
      shafts: RenderLightShafts::Engine,
      shaft_strength: 1.0,
      falloff: RenderLightFalloff::default(),
    }
  }
}
