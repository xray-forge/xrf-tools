use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

use crate::feature::image::resolve::render_dlss_preset::RenderDlssPreset;
use crate::feature::image::resolve::render_ray_reconstruction_preset::RenderRayReconstructionPreset;
use crate::view::output::render_scale::RenderScale;

/// Drawing size of the scene, its upscaling to the viewport, and the DLSS models.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderUpscalingSettings {
  /// Size the scene is drawn at before it is upscaled, from the viewport's own down to a third of each side. TAA, FSR
  /// and DLSS upscale over several frames; the other antialiasing modes use FSR 1.
  pub scale: RenderScale,
  /// RCAS sharpening of an upscaled or temporally resolved frame, from 0 for none to 1 for the most.
  #[setting(min = 0, max = 1, recommended = [0, 0.5])]
  pub sharpening: f32,
  /// DLSS super resolution model.
  pub dlss_preset: RenderDlssPreset,
  /// Whether DLSS ray reconstruction replaces super resolution, denoising and upscaling the frame in one network.
  ///
  /// It needs a GPU that supports it and a scene in linear light, from linear lighting or the late tonemap.
  pub is_ray_reconstructed: bool,
  /// DLSS ray reconstruction model.
  pub ray_reconstruction_preset: RenderRayReconstructionPreset,
}

impl Default for RenderUpscalingSettings {
  /// Returns drawing at the viewport's size, light sharpening and NVIDIA's model choices, without ray reconstruction.
  fn default() -> Self {
    Self {
      scale: RenderScale::Native,
      sharpening: 0.1,
      dlss_preset: RenderDlssPreset::Default,
      is_ray_reconstructed: false,
      ray_reconstruction_preset: RenderRayReconstructionPreset::Default,
    }
  }
}

impl RenderUpscalingSettings {
  /// Returns RCAS's `con` constant, `exp2(-stops)` with FSR's `stops = (1 - sharpening) * 2`.
  pub fn get_sharpness(&self) -> f32 {
    (-(1.0 - self.sharpening.clamp(0.0, 1.0)) * 2.0).exp2()
  }
}
