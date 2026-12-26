use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Reflections of glossy surfaces.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderReflectionMode {
  /// Engine reflections: the irradiance cube along the reflected direction, weighted by the surface's gloss.
  #[default]
  CubeMap,
  /// Screen-space reflections: a ray over the frame's depth finds the reflected colour, blended in by gloss and
  /// Fresnel.
  ///
  /// A ray that hits nothing falls back to the cube.
  ScreenSpace,
}
