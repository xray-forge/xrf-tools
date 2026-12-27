use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

use crate::feature::effects::render_glass_mode::RenderGlassMode;

/// Settings of glass.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderGlassSettings {
  /// Rendering method of glass, either X-Ray's blended texture or physically based glass that refracts and reflects.
  pub mode: RenderGlassMode,
  /// Refraction strength of refractive glass: 0 is flat, 1 is the designed bend.
  #[setting(min = 0, max = 2)]
  pub refraction: f32,
}

impl Default for RenderGlassSettings {
  /// Returns the engine's glass, with refractive glass at its designed strength.
  fn default() -> Self {
    Self {
      mode: RenderGlassMode::Blended,
      refraction: 1.0,
    }
  }
}

impl RenderGlassSettings {
  pub fn is_refractive(&self) -> bool {
    self.mode == RenderGlassMode::Refractive
  }
}
