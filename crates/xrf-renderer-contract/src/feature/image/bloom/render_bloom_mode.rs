use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Bloom drawn over the bright parts of the frame.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderBloomMode {
  /// Engine bloom (`phase_bloom`), set by the level's look.
  #[default]
  Separable,
  /// Mip-chain bloom: bright parts and self-lit surfaces of the finished frame, blurred over six halving sizes and
  /// back, then tonemapped and screened over the frame.
  MipChain,
}
