use serde::Serialize;

/// Number between bounds. Renderer settings take the bounds of the engine's console (`xrRender_console.cpp`) where the
/// engine has the setting.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingNumber {
  pub min: f32,
  pub max: f32,
  /// Whether it takes whole numbers only, as the engine's `CCC_Integer` does.
  pub is_integer: bool,
  /// Recommended range within the bounds, which holds the Base and Enhanced values: below it the effect shows
  /// artefacts, above it it costs more for little visible gain. `None` when not rated.
  pub recommended: Option<[f32; 2]>,
  /// Value above which results were measured to look the same and only cost more; `None` when not measured.
  pub wasted_above: Option<f32>,
}
