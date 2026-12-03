use serde::{Deserialize, Serialize};
use xrf_renderer_derive::RenderSettingSchema;

use crate::contract::feature::effects::render_glass_mode::RenderGlassMode;

/// How glass is drawn, and the refractive glass's strengths.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, RenderSettingSchema, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderGlassSettings {
  pub mode: RenderGlassMode,
  /// How far the refractive glass bends what is behind it, one as designed; none draws it flat.
  // The renderer's own: from flat to twice the designed bend.
  #[setting(min = 0, max = 2)]
  pub refraction: f32,
}

impl Default for RenderGlassSettings {
  /// The engine's glass, with the refractive glass's designed refraction for when it is drawn.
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
