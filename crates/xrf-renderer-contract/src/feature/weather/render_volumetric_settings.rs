use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

use crate::feature::weather::render_volumetric_mode::RenderVolumetricMode;

/// Rendering method of scattered light and the settings of the froxel volume.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderVolumetricSettings {
  /// Light scattered by the air, either X-Ray's shafts or a volume that the sun and every local light scatter in.
  pub mode: RenderVolumetricMode,
  /// Scattering strength of the froxel volume; 1 is the designed strength.
  #[setting(min = 0, max = 4)]
  pub intensity: f32,
  /// Preference for scattering forwards: 0 scatters evenly in all directions, 0.9 almost only ahead.
  #[setting(min = 0, max = 0.9)]
  pub anisotropy: f32,
  /// Depth of the froxel volume along the view, in metres.
  #[setting(min = 25, max = 300)]
  pub distance: f32,
}

impl Default for RenderVolumetricSettings {
  /// Returns the engine's shafts, with settings for the froxel volume.
  fn default() -> Self {
    Self {
      mode: RenderVolumetricMode::Shafts,
      intensity: 1.0,
      anisotropy: 0.25,
      distance: 120.0,
    }
  }
}

impl RenderVolumetricSettings {
  pub fn is_froxels(&self) -> bool {
    self.mode == RenderVolumetricMode::Froxels && self.intensity > 0.0 && self.distance > 0.0
  }
}
