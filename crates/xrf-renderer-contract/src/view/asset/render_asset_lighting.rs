use serde::{Deserialize, Serialize};

/// Lighting of an asset viewer, used in place of a level's weather: one directional light and a uniform ambient.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderAssetLighting {
  /// Elevation of the light above the horizon in degrees; 90 is directly overhead.
  pub sun_elevation: f32,
  /// Direction of the light around the vertical in degrees; 0 looks along renderer `+z`.
  pub sun_azimuth: f32,
  pub sun_intensity: f32,
  /// Colour of the light, each channel from 0 to 1.
  pub sun_color: [f32; 3],
  pub ambient_intensity: f32,
  pub ambient_color: [f32; 3],
}
