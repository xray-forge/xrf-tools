use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// DLSS super resolution model, for every quality mode unless `Default`.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderDlssPreset {
  /// NVIDIA's choice, which a driver update may change: K for DLAA, Quality and Balanced, M for Performance, L for
  /// Ultra Performance.
  #[default]
  Default,
  /// Transformer model like K, with slightly less ghosting and more flicker.
  J,
  /// Transformer model with the best image and the highest cost.
  K,
  /// NVIDIA's model for Ultra Performance.
  L,
  /// NVIDIA's model for Performance.
  M,
}
