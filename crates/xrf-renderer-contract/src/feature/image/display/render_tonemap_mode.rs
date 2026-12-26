use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Point of the frame at which it is tonemapped.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderTonemapMode {
  /// Engine order: the combine pass tonemaps the lit scene, and later forward passes draw tonemapped colour.
  #[default]
  Combine,
  /// Late tonemapping: the scene stays exposed linear light through every pass and the resolve, as upscalers expect.
  ///
  /// The window pass then applies the engine's curve once, at the viewport's size.
  Output,
}
