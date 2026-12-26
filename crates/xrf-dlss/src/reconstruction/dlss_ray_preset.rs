/// NGX's ray reconstruction model: NVIDIA's default, or one used for every quality.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum DlssRayPreset {
  /// NVIDIA's default, which a driver update may change.
  #[default]
  Default,
  /// DLSS 4's transformer model.
  D,
  /// Another DLSS 4 model, which NVIDIA's guides do not describe.
  E,
  /// DLSS 4.5's second-generation transformer model.
  F,
}

#[cfg(xrf_dlss_sdk)]
impl DlssRayPreset {
  /// Returns the value of NGX's ray reconstruction preset hint.
  pub(crate) fn to_hint(self) -> u32 {
    use crate::ngx::bindings::*;

    let hint: NVSDK_NGX_RayReconstruction_Hint_Render_Preset = match self {
      Self::Default => {
        NVSDK_NGX_RayReconstruction_Hint_Render_Preset_NVSDK_NGX_RayReconstruction_Hint_Render_Preset_Default
      }
      Self::D => NVSDK_NGX_RayReconstruction_Hint_Render_Preset_NVSDK_NGX_RayReconstruction_Hint_Render_Preset_D,
      Self::E => NVSDK_NGX_RayReconstruction_Hint_Render_Preset_NVSDK_NGX_RayReconstruction_Hint_Render_Preset_E,
      Self::F => NVSDK_NGX_RayReconstruction_Hint_Render_Preset_NVSDK_NGX_RayReconstruction_Hint_Render_Preset_F,
    };

    // A C enum is signed on Windows and unsigned elsewhere; the hint's bits are the same.
    u32::from_ne_bytes(hint.to_ne_bytes())
  }
}
