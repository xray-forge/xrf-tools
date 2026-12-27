use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Point of the frame at which it is tonemapped.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderTonemapMode {
  /// X-Ray's order: the lit scene is tonemapped once it is combined, and later passes draw colours that are already
  /// tonemapped.
  #[default]
  Combine,
  /// Late tonemapping: the scene stays linear light through every pass, as upscalers expect, and is tonemapped once at
  /// the viewport's size.
  Output,
}
