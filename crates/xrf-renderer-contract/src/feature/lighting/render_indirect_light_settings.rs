use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

use crate::feature::lighting::render_indirect_light_mode::RenderIndirectLightMode;

/// Screen-space indirect light: one bounce of sunlight and lamplight between visible surfaces.
///
/// It uses VBAO's search, and shares it when VBAO is the occlusion method. Past a radius of eight metres the steps lie
/// too far apart to follow a surface.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderIndirectLightSettings {
  /// Light that surfaces bounce onto each other, either none or one bounce between the surfaces on screen.
  pub mode: RenderIndirectLightMode,
  /// Strength of the bounced light; 1 adds all of it, and more makes up for light from off the screen.
  #[setting(min = 0, max = 4)]
  pub intensity: f32,
  /// Radius light is gathered from, in metres; at least the ambient occlusion's radius.
  #[setting(min = 0.5, max = 8)]
  pub radius: f32,
  /// Search steps beyond the ambient occlusion's radius.
  #[setting(
    min = RenderIndirectLightSettings::STEPS_RANGE.0,
    max = RenderIndirectLightSettings::STEPS_RANGE.1,
    recommended = [2, 4],
    wasted_above = 4
  )]
  pub steps: u32,
}

impl Default for RenderIndirectLightSettings {
  /// Returns no bounced light, with settings for when it is gathered.
  fn default() -> Self {
    Self {
      mode: RenderIndirectLightMode::Ambient,
      intensity: 1.0,
      radius: 3.0,
      steps: 2,
    }
  }
}

impl RenderIndirectLightSettings {
  /// Allowed range of `steps`.
  pub const STEPS_RANGE: (u32, u32) = (1, 8);

  /// Returns whether indirect light is gathered: the mode is on and the intensity is above zero.
  pub fn is_drawn(&self) -> bool {
    self.mode == RenderIndirectLightMode::ScreenSpace && self.intensity > 0.0
  }
}
