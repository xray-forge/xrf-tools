use serde::Serialize;
use xray_level::LevelDynamicLight;

/// Static light from the bundle (`CLight_DB::Load`): spot flag, colour and range in metres.
///
/// Engines light spots as points, ignoring the cone.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelObjectLight {
  pub is_spot: bool,
  /// Linear diffuse colour as authored.
  pub color: [f32; 3],
  pub range: f32,
}

impl From<&LevelDynamicLight> for LevelObjectLight {
  fn from(light: &LevelDynamicLight) -> Self {
    Self {
      is_spot: light.kind == LevelDynamicLight::KIND_SPOT,
      color: [light.diffuse.r, light.diffuse.g, light.diffuse.b],
      range: light.range,
    }
  }
}
