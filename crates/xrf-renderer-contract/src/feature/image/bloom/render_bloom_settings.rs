use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Console settings of the engine's bloom (`phase_bloom`), within the ranges `xrRender_console.cpp` registers.
///
/// The least `strength` is the extended engine's; the vanilla engine's is 0.5.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderBloomSettings {
  /// Whether X-Ray's bloom is drawn; the mip-chain bloom replaces it when that method is chosen.
  pub is_enabled: bool,
  /// Value subtracted from the brightness that scales the blur; a higher one leaves only brighter parts glowing
  /// (`r2_ls_bloom_threshold`).
  #[setting(min = 0, max = 1)]
  pub threshold: f32,
  /// Blur radius, in texels of the 256 by 256 bloom target (`r2_ls_bloom_kernel_g`).
  #[setting(min = 1, max = 7)]
  pub radius: f32,
  /// Blur strength (`r2_ls_bloom_kernel_scale`).
  #[setting(min = 0.05, max = 2)]
  pub strength: f32,
}

impl RenderBloomSettings {
  /// Console defaults of the vanilla engine, which bloom the whole frame.
  pub const VANILLA: Self = Self {
    is_enabled: true,
    threshold: 0.00001,
    radius: 3.0,
    strength: 0.7,
  };
}

impl Default for RenderBloomSettings {
  /// Returns bloom switched off, for a scene whose look sets none.
  fn default() -> Self {
    Self {
      is_enabled: false,
      ..Self::VANILLA
    }
  }
}
