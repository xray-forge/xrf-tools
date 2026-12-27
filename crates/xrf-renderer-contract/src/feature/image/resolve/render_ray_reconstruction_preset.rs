use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// DLSS ray reconstruction model, for every quality mode unless `Default`.
///
/// `Default` uses E under linear lighting, as F there breaks dark foliage against a bright sky into coloured blotches,
/// and D holds sun glints on moving water for seconds.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderRayReconstructionPreset {
  /// NVIDIA's choice, which a driver update may change, but model E in linear light.
  #[default]
  Default,
  /// Transformer model of DLSS 4, the one games ship.
  D,
  /// Another model of DLSS 4, not described in NVIDIA's guides.
  E,
  /// Second-generation transformer model of DLSS 4.5, NVIDIA's current choice.
  F,
}
