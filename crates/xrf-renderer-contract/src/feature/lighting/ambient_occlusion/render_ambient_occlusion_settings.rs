use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

use crate::feature::lighting::ambient_occlusion::render_ambient_occlusion_gtao_settings::RenderAmbientOcclusionGtaoSettings;
use crate::feature::lighting::ambient_occlusion::render_ambient_occlusion_method::RenderAmbientOcclusionMethod;
use crate::feature::lighting::ambient_occlusion::render_ambient_occlusion_rtao_settings::RenderAmbientOcclusionRtaoSettings;
use crate::feature::lighting::ambient_occlusion::render_ambient_occlusion_vbao_settings::RenderAmbientOcclusionVbaoSettings;

/// Ambient occlusion searched in the frame's depth at half resolution, like the engine's SSAO.
///
/// It darkens the hemisphere and ambient light on top of the baked hemisphere occlusion. `radius` and the strengths
/// apply to every method.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderAmbientOcclusionSettings {
  /// Whether nearby geometry darkens the ambient light, as in creases and corners.
  pub is_enabled: bool,
  /// Method that finds the occlusion. The traced method is accumulated and filtered as the visibility bitmask's
  /// settings say.
  pub method: RenderAmbientOcclusionMethod,
  /// Radius around a point within which geometry occludes it, in metres.
  #[setting(min = 0.1, max = 8)]
  pub radius: f32,
  /// Darkness of the occlusion, as a power: 0 for none, 1 for the method's own result, 2 for its square.
  #[setting(min = 0, max = 2)]
  pub strength: f32,
  /// Share of the occlusion that grass and leaves take: 1 for all of it, 0 for none. The search takes every blade for a
  /// solid block, so whole it blackens the inside of a tuft.
  #[setting(min = 0, max = 1)]
  pub plant_strength: f32,
  pub gtao: RenderAmbientOcclusionGtaoSettings,
  pub vbao: RenderAmbientOcclusionVbaoSettings,
  pub rtao: RenderAmbientOcclusionRtaoSettings,
}

impl Default for RenderAmbientOcclusionSettings {
  /// Returns XeGTAO's settings with a radius of one metre.
  fn default() -> Self {
    Self {
      is_enabled: true,
      method: RenderAmbientOcclusionMethod::Gtao,
      radius: 1.0,
      strength: 1.0,
      plant_strength: 0.5,
      gtao: RenderAmbientOcclusionGtaoSettings::default(),
      vbao: RenderAmbientOcclusionVbaoSettings::default(),
      rtao: RenderAmbientOcclusionRtaoSettings::default(),
    }
  }
}

impl RenderAmbientOcclusionSettings {
  /// Returns whether the method is GTAO.
  pub fn is_gtao(&self) -> bool {
    self.method == RenderAmbientOcclusionMethod::Gtao
  }

  /// Returns whether the method is RTAO, which needs a GPU that traces rays.
  pub fn is_traced(&self) -> bool {
    self.method == RenderAmbientOcclusionMethod::Rtao
  }
}
