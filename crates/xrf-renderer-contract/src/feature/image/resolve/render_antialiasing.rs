use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Edge smoothing of a viewport's finished frame.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderAntialiasing {
  /// No smoothing.
  #[default]
  None,
  /// One pass over the frame's edges: the softest and cheapest method.
  Fxaa,
  /// Three passes over the frame's edges: crisp and stable.
  Smaa,
  /// Temporal antialiasing: each frame is jittered within the pixel and resolved with earlier frames.
  Taa,
  /// FSR 3.1, AMD's temporal upscaler, which also tracks motion, disocclusion, shading changes, reactivity and thin
  /// features.
  Fsr,
  /// DLSS, NVIDIA's learned temporal upscaler; needs an RTX GPU and falls back to FSR without one.
  Dlss,
}

impl RenderAntialiasing {
  /// Returns whether the method resolves jittered frames with their history, which jitters every scene pass.
  pub fn is_temporal(self) -> bool {
    matches!(self, Self::Taa | Self::Fsr | Self::Dlss)
  }

  /// Returns the method in use on this GPU: DLSS becomes FSR unless `has_dlss`.
  pub fn get_available(self, has_dlss: bool) -> Self {
    match self {
      Self::Dlss if !has_dlss => Self::Fsr,
      other => other,
    }
  }
}
