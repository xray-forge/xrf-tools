use xray_level::LevelLightRole;

use crate::light::source::light_roles::LightRoles;
use crate::light::source::light_sources::LightSources;

/// Face that last fully blocked each light, remembered between neighbouring points (`R_Light::tri`).
///
/// The same face most likely blocks the light at the next point, which one triangle test then settles
/// ([`crate::light::point::light_point::LightPoint::evaluate_remembering`]). It lights `labx8` ten times faster with
/// the same result.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct LightOccluders {
  faces: LightRoles<Vec<Option<u32>>>,
}

impl LightOccluders {
  /// Creates an empty memory for `lights`.
  pub(crate) fn new(lights: &LightSources) -> Self {
    Self {
      faces: lights.map(|_, lights| vec![None; lights.len()]),
    }
  }

  /// Returns the face remembered for light `number` of `role`.
  pub(crate) fn get(&self, role: LevelLightRole, number: usize) -> Option<u32> {
    self.faces.get(role).get(number).copied().flatten()
  }

  /// Remembers `face` for light `number` of `role`.
  pub(crate) fn set(&mut self, role: LevelLightRole, number: usize, face: u32) {
    if let Some(slot) = self.faces.get_mut(role).get_mut(number) {
      *slot = Some(face);
    }
  }
}
