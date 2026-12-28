use xray_level::LevelLight;
use xrf_math::glam::Vec3;

/// Light of `build.lights` as the compilers use it (`R_Light`, `xrLC_Light/R_light.h`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightSource {
  /// Whether the light shines along `direction` (`LT_DIRECT`) instead of from `position`.
  pub is_directional: bool,
  /// Whether the light is a point light (`LT_POINT`), skipped out of its range; any other kind reaches everywhere.
  pub is_point: bool,
  pub diffuse: Vec3,
  pub position: Vec3,
  /// Direction the light travels, opposite to a ray toward it.
  pub direction: Vec3,
  pub range: f32,
  pub range_squared: f32,
  /// Constant, linear and quadratic factors.
  pub attenuation: [f32; 3],
  /// Amount xrLC subtracts from a static point light with distance, so it ends at its range (`R_Light::falloff`).
  pub falloff: f32,
  pub energy: f32,
}

impl LightSource {
  /// Returns whether the light reaches a sphere (`base_lighting::select`, `xrDO_Light/base_lighting.cpp`).
  ///
  /// Only a point light can fail to, when its range ends short of the sphere.
  pub fn reaches(&self, center: Vec3, radius: f32) -> bool {
    !self.is_point || center.distance(self.position) <= radius + self.range
  }
}

impl From<&LevelLight> for LightSource {
  fn from(light: &LevelLight) -> Self {
    Self {
      is_directional: light.is_directional(),
      is_point: light.is_point(),
      diffuse: Vec3::from(&light.diffuse),
      position: Vec3::from(&light.position),
      direction: Vec3::from(&light.direction),
      range: light.range,
      range_squared: light.range_squared,
      attenuation: [
        light.attenuation_constant,
        light.attenuation_linear,
        light.attenuation_quadratic,
      ],
      falloff: light.falloff,
      energy: light.energy,
    }
  }
}
