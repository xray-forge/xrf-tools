use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Rendering method of glass.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderGlassMode {
  /// Engine glass: the base texture blended over the scene behind, mixed towards the sky cube where the glass is thin.
  #[default]
  Blended,
  /// Physically based glass: it refracts the scene behind, blurs it where dirty, reflects the sky by Fresnel and shows
  /// the sun's highlight.
  Refractive,
}
