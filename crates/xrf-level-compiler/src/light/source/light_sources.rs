use xray_level::{LevelLightRole, LevelLightsFile};
use xrf_math::glam::Vec3;

use crate::light::source::light_roles::LightRoles;
use crate::light::source::light_source::LightSource;

/// Lights of each role, in `build.lights` order.
pub type LightSources = LightRoles<Vec<LightSource>>;

impl LightSources {
  /// Creates the lights of each role from `file`.
  pub fn from_file(file: &LevelLightsFile) -> Self {
    Self::from_fn(|role| file.get_role_lights(role).map(LightSource::from).collect())
  }

  /// Creates a set with only the sky's lights.
  pub fn only_sky(sky: &[LightSource]) -> Self {
    Self {
      rgb: Vec::new(),
      hemi: sky.to_vec(),
      sun: Vec::new(),
    }
  }

  /// Returns the lights of each role that reach a sphere ([`LightSource::reaches`]), by index in their role.
  pub fn select_reaching(&self, center: Vec3, radius: f32) -> LightRoles<Vec<u32>> {
    self.map(|_: LevelLightRole, lights| {
      (0..lights.len() as u32)
        .filter(|light| lights[*light as usize].reaches(center, radius))
        .collect()
    })
  }
}
