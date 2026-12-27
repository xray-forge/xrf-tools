use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Bloom drawn over the bright parts of the frame.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderBloomMode {
  /// X-Ray's bloom, set by the level's look (`phase_bloom`).
  #[default]
  Separable,
  /// Bright parts and self-lit surfaces of the finished frame, blurred over six halving sizes and back and laid over
  /// the frame.
  MipChain,
}
