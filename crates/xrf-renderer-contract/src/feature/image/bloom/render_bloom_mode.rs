use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Bloom drawn over the bright parts of the frame.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderBloomMode {
  /// Blur of the bright parts at one fixed size, across and then down, with the settings of the level's look.
  #[default]
  Separable,
  /// Bright parts and self-lit surfaces of the finished frame, blurred over six halving sizes and back and laid over
  /// the frame.
  MipChain,
}
