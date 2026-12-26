/// NGX's super resolution model: NVIDIA's default for each quality, or one used for every quality.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum DlssPreset {
  /// NVIDIA's default, which a driver update may change: K for DLAA, Quality and Balanced, M for Performance, L for
  /// Ultra Performance.
  #[default]
  Default,
  /// Transformer, like K, with slightly less ghosting and more flicker.
  J,
  /// Transformer with the best image, at the highest cost.
  K,
  /// NVIDIA's model for Ultra Performance.
  L,
  /// NVIDIA's model for Performance.
  M,
}

#[cfg(xrf_dlss_sdk)]
impl DlssPreset {
  /// Returns the value of NGX's render preset hint.
  pub(crate) fn to_hint(self) -> u32 {
    use crate::ngx::bindings::*;

    let hint: NVSDK_NGX_DLSS_Hint_Render_Preset = match self {
      Self::Default => NVSDK_NGX_DLSS_Hint_Render_Preset_NVSDK_NGX_DLSS_Hint_Render_Preset_Default,
      Self::J => NVSDK_NGX_DLSS_Hint_Render_Preset_NVSDK_NGX_DLSS_Hint_Render_Preset_J,
      Self::K => NVSDK_NGX_DLSS_Hint_Render_Preset_NVSDK_NGX_DLSS_Hint_Render_Preset_K,
      Self::L => NVSDK_NGX_DLSS_Hint_Render_Preset_NVSDK_NGX_DLSS_Hint_Render_Preset_L,
      Self::M => NVSDK_NGX_DLSS_Hint_Render_Preset_NVSDK_NGX_DLSS_Hint_Render_Preset_M,
    };

    // A C enum is signed on Windows and unsigned elsewhere; the hint's bits are the same.
    u32::from_ne_bytes(hint.to_ne_bytes())
  }
}
