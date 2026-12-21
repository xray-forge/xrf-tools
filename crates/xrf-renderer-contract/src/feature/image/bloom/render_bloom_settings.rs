use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// The engine's bloom (`phase_bloom`): the bright part of the frame blurred over it, as the console sets it, each value
/// held to the range `xrRender_console.cpp` registers for its command.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderBloomSettings {
  pub is_enabled: bool,
  /// `r2_ls_bloom_threshold`: what the summed brightness loses before it scales the blur.
  #[setting(min = 0, max = 1)]
  pub threshold: f32,
  /// `r2_ls_bloom_kernel_g`: the blur's radius, in texels of its 256-square target.
  #[setting(min = 1, max = 7)]
  pub radius: f32,
  /// `r2_ls_bloom_kernel_scale`: how strong the blur is, from the extended engine's least (the vanilla engine's is
  /// 0.5).
  #[setting(min = 0.05, max = 2)]
  pub strength: f32,
}

impl RenderBloomSettings {
  /// The vanilla engine's console defaults, which bloom the whole frame.
  pub const VANILLA: Self = Self {
    is_enabled: true,
    threshold: 0.00001,
    radius: 3.0,
    strength: 0.7,
  };
}

impl Default for RenderBloomSettings {
  /// None: a scene the level's look does not bloom.
  fn default() -> Self {
    Self {
      is_enabled: false,
      ..Self::VANILLA
    }
  }
}
