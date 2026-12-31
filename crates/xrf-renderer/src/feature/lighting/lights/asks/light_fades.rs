use xrf_math::glam::Vec3;
use xrf_visual::{LightDescription, LightKind};

use crate::lighting::lamp::light_basis::LightBasis;
use crate::lighting::lamp::light_shadow_size::LIGHT_SHADOW_POINT_FACES;

/// Fade factors of a light: whole, as a shadowed spot fades, per face, as a shadowed point's omni parts fade, and the
/// most any part shows.
pub(crate) struct LightFades {
  pub whole: f32,
  pub faces: [f32; 6],
  pub shown: f32,
}

impl LightFades {
  /// No fade, as for an unshadowed light.
  pub(crate) const WHOLE: Self = Self {
    whole: 1.0,
    faces: [1.0; 6],
    shown: 1.0,
  };

  /// Returns a shadowed light's fades seen from `eye` (`light::get_LOD`), between the `start` and `end` screen areas.
  pub(crate) fn of(light: &LightDescription, basis: &LightBasis, eye: Vec3, (start, end): (f32, f32)) -> Self {
    if matches!(light.kind, LightKind::Spot) {
      let fade: f32 = LightBasis::get_light_lod(basis.get_spatial_sphere(light), eye, start, end);

      return Self {
        whole: fade,
        faces: [1.0; 6],
        shown: fade,
      };
    }

    let faces: [f32; 6] = LIGHT_SHADOW_POINT_FACES
      .map(|(direction, _)| LightBasis::get_light_lod(basis.get_face_sphere(light, direction), eye, start, end));

    Self {
      whole: 1.0,
      faces,
      shown: faces.into_iter().fold(0.0, f32::max),
    }
  }
}
