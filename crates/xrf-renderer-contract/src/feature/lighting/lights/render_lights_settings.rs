use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

use crate::feature::lighting::model::render_light_falloff::RenderLightFalloff;
use crate::feature::weather::render_light_shafts::RenderLightShafts;

/// Settings of the level's local lights, which are binned into clusters of the view and drawn in one pass after the
/// sun.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderLightsSettings {
  /// Whether lamps and the level's other local lights are drawn.
  pub is_enabled: bool,
  /// Whether the lights of the level file are drawn too, on top of the lightmaps that already hold them.
  pub is_level_lights: bool,
  /// Whether the lights that are set to cast shadows cast them.
  pub is_shadowed: bool,
  /// Whether shadowed lights scatter light shafts in the froxel volume.
  pub is_volumetric: bool,
  /// Choice of the shadowed lamps that scatter light shafts, either those with shafts of their own or every one.
  pub shafts: RenderLightShafts,
  /// Strength of every lamp's shafts; 1 is as authored.
  #[setting(min = 0, max = 4)]
  pub shaft_strength: f32,
  /// Falloff of lamps, at the anchored light level only.
  pub falloff: RenderLightFalloff,
}

impl RenderLightsSettings {
  /// Returns whether the lights are drawn and cast shadows.
  pub fn is_shadowing(&self) -> bool {
    self.is_enabled && self.is_shadowed
  }
}

impl Default for RenderLightsSettings {
  /// Returns the dynamic lights: every one with its shafts, and none of the level file's.
  fn default() -> Self {
    Self {
      is_enabled: true,
      is_level_lights: false,
      is_shadowed: true,
      is_volumetric: true,
      shafts: RenderLightShafts::PerLight,
      shaft_strength: 1.0,
      falloff: RenderLightFalloff::default(),
    }
  }
}
