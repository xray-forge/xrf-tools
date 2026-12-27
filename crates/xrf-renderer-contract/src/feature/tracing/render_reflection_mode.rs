use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Reflections of glossy surfaces.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderReflectionMode {
  /// X-Ray's reflections, read from the sky's cube along the reflected direction and weighted by the surface's gloss.
  #[default]
  CubeMap,
  /// Reflections of what is on screen, found by a ray over the frame's depth. A ray that hits nothing falls back to the
  /// reflection probe.
  ScreenSpace,
}
