use xrf_dlss::{DlssPreset, DlssQuality, DlssRayPreset};
use xrf_renderer_contract::{RenderDlssPreset, RenderRayReconstructionPreset, RenderScale, RenderUpscalingSettings};

/// Quality mode and models requested from DLSS, chosen by the view's upscaling settings.
pub(crate) struct DlssModes {
  pub upscaling: RenderUpscalingSettings,
  /// Whether the view is lit in linear light, for which NVIDIA's default ray reconstruction model fails.
  pub is_light_linear: bool,
}

impl DlssModes {
  /// Returns the quality mode closest to the scale; Ultra Quality uses Quality's range, since DLSS has no mode for it.
  pub(crate) fn get_quality(&self) -> DlssQuality {
    match self.upscaling.scale {
      RenderScale::Native => DlssQuality::Native,
      RenderScale::UltraQuality | RenderScale::Quality => DlssQuality::Quality,
      RenderScale::Balanced => DlssQuality::Balanced,
      RenderScale::Performance => DlssQuality::Performance,
      RenderScale::UltraPerformance => DlssQuality::UltraPerformance,
    }
  }

  /// Returns the NGX render preset for the upscaling model.
  pub(crate) fn get_preset(&self) -> DlssPreset {
    match self.upscaling.dlss_preset {
      RenderDlssPreset::Default => DlssPreset::Default,
      RenderDlssPreset::J => DlssPreset::J,
      RenderDlssPreset::K => DlssPreset::K,
      RenderDlssPreset::L => DlssPreset::L,
      RenderDlssPreset::M => DlssPreset::M,
    }
  }

  /// Returns the NGX render preset for the ray reconstruction model.
  ///
  /// Preset F, NVIDIA's default, turns dark canopy against a bright sky into single-colour blotches under linear
  /// lighting, the more so the darker the input; D and E do not. D leaves a moving sun glint on water burnt in for
  /// seconds, which E clears at once.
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
