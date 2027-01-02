use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

use crate::feature::image::bloom::render_bloom_mode::RenderBloomMode;

/// Bloom method and the settings of the mip-chain bloom.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderMipChainBloomSettings {
  /// Bloom method, either a separable blur or a mip chain that blurs the bright parts over six halving sizes.
  pub mode: RenderBloomMode,
  /// Power the finished frame is raised to before it blooms; a higher value leaves only brighter parts glowing.
  #[setting(min = 1, max = 10)]
  pub threshold: f32,
  /// Exposure the bloom is tonemapped at; higher is brighter.
  #[setting(min = 1, max = 100)]
  pub exposure: f32,
  /// Spread of the blur's samples at each halving size, in texels; higher widens the glow.
  #[setting(min = 1, max = 5)]
  pub blur: f32,
  /// Saturation of the bloom: 0 is grey, 1 is unchanged.
  #[setting(min = 0, max = 10)]
  pub vibrance: f32,
  /// Strength of the sky's bloom relative to the rest of the frame.
  #[setting(min = 0, max = 10)]
  pub sky: f32,
}

impl Default for RenderMipChainBloomSettings {
  /// Returns the separable bloom, with the mip-chain bloom at its shipped strengths but a threshold of 5.
  fn default() -> Self {
    Self {
      mode: RenderBloomMode::Separable,
      threshold: 5.0,
      exposure: 3.0,
      blur: 3.0,
      vibrance: 1.0,
      sky: 0.6,
    }
  }
}

impl RenderMipChainBloomSettings {
  pub fn is_mip_chain(&self) -> bool {
    self.mode == RenderBloomMode::MipChain
  }
}
