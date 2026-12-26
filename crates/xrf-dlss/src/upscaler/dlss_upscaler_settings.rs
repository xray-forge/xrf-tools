use crate::dlss_quality::DlssQuality;
use crate::upscaler::dlss_preset::DlssPreset;

/// Settings an upscaler is created for; changing any needs a new one.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DlssUpscalerSettings {
  /// Output size in pixels.
  pub output: (u32, u32),
  pub quality: DlssQuality,
  pub preset: DlssPreset,
  /// Whether the colour is linear light, which NGX then exposes itself.
  pub is_hdr: bool,
}
