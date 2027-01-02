use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Smoothing of visible colour bands in the sky's gradients.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderDebandingMode {
  /// The sky unchanged, as its texture holds it.
  #[default]
  Off,
  /// The sky and its clouds smoothed, by averaging each texel with neighbours less than one colour step apart.
  Smoothed,
}
