use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

use crate::feature::lighting::render_contact_shadow_mode::RenderContactShadowMode;

/// Most local lights a pixel marches contact shadows towards; the size of an array in the lights' shader.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub const RENDER_MAX_CONTACT_SHADOW_LIGHTS: u32 = 8;

/// Contact shadows, found in the frame's depth.
///
/// They add the small shadows that the sun's cascades and the lights' maps are too coarse for. A light that casts no
/// shadow gets none, and a ray longer than a few metres finds nothing useful on screen.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderContactShadowSettings {
  /// Small shadows added to the shadow maps, either none or ones found in the frame's depth.
  pub mode: RenderContactShadowMode,
  /// Length of each pixel's ray in metres, which never passes a local light.
  #[setting(min = 0, max = 4)]
  pub length: f32,
  /// Share of the light a hit blocks; 1 blocks all of it.
  #[setting(min = 0, max = 1)]
  pub intensity: f32,
  /// Depth behind a visible surface that counts as solid, in metres near the camera; it grows with distance.
  #[setting(min = 0.01, max = 1)]
  pub thickness: f32,
  /// Depth reads along each ray.
  #[setting(min = 4, max = 64, recommended = [8, 32], wasted_above = 32)]
  pub steps: u32,
  /// Whether the sun's rays are marched at the frame's full size rather than half.
  ///
  /// At half size thin blades of grass flicker under temporal antialiasing. A frame upscaled from half its size or less
  /// is always marched at full size.
  pub is_full_resolution: bool,
  /// Most shadowed local lights each pixel marches towards, strongest first; 0 leaves the sun's contact shadows only.
  #[setting(min = 0, max = RENDER_MAX_CONTACT_SHADOW_LIGHTS)]
  pub lights: u32,
}

impl Default for RenderContactShadowSettings {
  /// Returns no contact shadows, with settings for when they are drawn.
  fn default() -> Self {
    Self {
      mode: RenderContactShadowMode::CascadesOnly,
      length: 0.6,
      intensity: 1.0,
      thickness: 0.1,
      steps: 16,
      is_full_resolution: false,
      lights: 4,
    }
  }
}

impl RenderContactShadowSettings {
  /// Returns whether contact shadows are drawn: the mode is on and every strength is above zero.
  pub fn is_drawn(&self) -> bool {
    self.mode == RenderContactShadowMode::ScreenSpace
      && self.length > 0.0
      && self.intensity > 0.0
      && self.thickness > 0.0
      && self.steps > 0
  }

  /// Returns the most local lights each pixel marches towards, or 0 while contact shadows are not drawn.
  pub fn get_light_count(&self) -> u32 {
    if self.is_drawn() {
      self.lights.min(RENDER_MAX_CONTACT_SHADOW_LIGHTS)
    } else {
      0
    }
  }
}
