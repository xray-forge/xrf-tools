use serde::Serialize;
use xray_level::LevelDynamicLight;
use xrf_math::Vector3d;

/// Sun xrLC compiled the level with, from the light chunk.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelSunDescription {
  /// Light direction in level axes.
  pub direction: Vector3d,
  /// Diffuse colour as compiled.
  pub color: [f32; 3],
}

impl LevelSunDescription {
  /// Describes the level's sun light, or returns `None` without one.
  pub fn of(light: Option<&LevelDynamicLight>) -> Option<Self> {
    light.map(|sun| Self {
      color: [sun.diffuse.r, sun.diffuse.g, sun.diffuse.b],
      direction: sun.direction,
    })
  }
}
