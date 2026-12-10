use xrf_dlss::{DlssPreset, DlssQuality, DlssRayPreset};

use crate::contract::feature::image::resolve::render_dlss_preset::RenderDlssPreset;
use crate::contract::feature::image::resolve::render_ray_reconstruction_preset::RenderRayReconstructionPreset;
use crate::contract::feature::image::resolve::render_upscaling_settings::RenderUpscalingSettings;
use crate::contract::view::output::render_scale::RenderScale;

/// The quality mode and models DLSS is asked for, as the view's upscaling settings choose them.
pub(crate) struct DlssModes {
  pub upscaling: RenderUpscalingSettings,
  /// Whether the view is lit in linear light, which NVIDIA's pick of a ray reconstruction model breaks on.
  pub is_light_linear: bool,
}

impl DlssModes {
  /// The quality mode drawing at about the scale's share: Ultra Quality draws within Quality's range, DLSS offering no
  /// mode of its own for it.
  pub(crate) fn get_quality(&self) -> DlssQuality {
    match self.upscaling.scale {
      RenderScale::Native => DlssQuality::Native,
      RenderScale::UltraQuality | RenderScale::Quality => DlssQuality::Quality,
      RenderScale::Balanced => DlssQuality::Balanced,
      RenderScale::Performance => DlssQuality::Performance,
      RenderScale::UltraPerformance => DlssQuality::UltraPerformance,
    }
  }

  /// The render preset hint NGX takes for the model upscaling.
  pub(crate) fn get_preset(&self) -> DlssPreset {
    match self.upscaling.dlss_preset {
      RenderDlssPreset::Default => DlssPreset::Default,
      RenderDlssPreset::J => DlssPreset::J,
      RenderDlssPreset::K => DlssPreset::K,
      RenderDlssPreset::L => DlssPreset::L,
      RenderDlssPreset::M => DlssPreset::M,
    }
  }

  /// The render preset hint NGX takes for the model reconstructing rays: F, NVIDIA's pick, breaks linear lighting's
  /// dark canopy against a bright sky into single-colour blotches, the darker the input the more, which D and E take
  /// clean; D keeps a moving sun's glint on water as a burn for seconds, which E clears at once.
  pub(crate) fn get_ray_preset(&self) -> DlssRayPreset {
    match self.upscaling.ray_reconstruction_preset {
      RenderRayReconstructionPreset::Default if self.is_light_linear => DlssRayPreset::E,
      RenderRayReconstructionPreset::Default => DlssRayPreset::Default,
      RenderRayReconstructionPreset::D => DlssRayPreset::D,
      RenderRayReconstructionPreset::E => DlssRayPreset::E,
      RenderRayReconstructionPreset::F => DlssRayPreset::F,
    }
  }
}
