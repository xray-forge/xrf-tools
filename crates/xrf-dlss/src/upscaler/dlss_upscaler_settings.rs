use crate::dlss_quality::DlssQuality;
use crate::upscaler::dlss_preset::DlssPreset;

/// What an upscaler is made for; any other needs another one.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DlssUpscalerSettings {
  /// The pixels it upscales into.
  pub output: (u32, u32),
  pub quality: DlssQuality,
  pub preset: DlssPreset,
  /// Whether its colour is linear light, which NGX then exposes itself.
  pub is_hdr: bool,
}
