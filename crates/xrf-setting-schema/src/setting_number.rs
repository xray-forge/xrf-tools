use serde::Serialize;

/// A number the settings take between bounds, held to them: for the renderer, the engine console's own where the engine
/// has the setting (`xrRender_console.cpp`), the renderer's where it does not.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingNumber {
  pub min: f32,
  pub max: f32,
  /// Whether it is whole, as an engine's `CCC_Integer` is.
  pub is_integer: bool,
  /// Whether it may be none, unset, which no bound holds (an `Option` of a number).
  pub is_optional: bool,
  /// The range xrf recommends within the bounds, Base's and Enhanced's values within it: below it the effect shows
  /// misses or artefacts, past it it costs more for little visible gain; none where it is not rated.
  pub recommended: Option<[f32; 2]>,
  /// The value past which a higher one was measured to look the same and only cost more; none where it was not.
  pub wasted_above: Option<f32>,
}
