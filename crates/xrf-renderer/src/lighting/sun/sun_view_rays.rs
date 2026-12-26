use xrf_math::glam::{Mat4, Vec3, Vec4};
use xrf_renderer_contract::CameraView;

use crate::lighting::sun::sun_view_ray::SunViewRay;

/// Four edges of the view, along which the sun's cascades are placed in turn: each cascade starts where the edges leave
/// the one before it (the `rays` of `render_phase_sun.cpp`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct SunViewRays {
  pub rays: [SunViewRay; 4],
  /// Edges at their start on the near plane; every cascade holds their first stretch.
  pub near: [SunViewRay; 4],
}

impl SunViewRays {
  /// Creates the edges at the view's near plane, with the corners in the order `-x -y`, `+x -y`, `-x +y`, `+x +y`. They
  /// run from the eye through each corner, or along the view for parallel rays.
  pub(crate) fn new(view: &CameraView) -> Self {
    let inverse: Mat4 = view.get_view_projection().inverse();
    let look: Vec3 = view.get_look();
    let is_orthographic: bool = view.is_orthographic();
    let corner = |index: usize| -> SunViewRay {
      let x: f32 = if index & 1 != 0 { 1.0 } else { -1.0 };
      let y: f32 = if index & 2 != 0 { 1.0 } else { -1.0 };
      // Reversed depth: one is the near plane.
      let point: Vec4 = inverse * Vec4::new(x, y, 1.0, 1.0);
      let origin: Vec3 = point.truncate() / point.w;

      SunViewRay {
        origin,
        direction: if is_orthographic {
          look
        } else {
          (origin - view.position).normalize_or_zero()
        },
      }
    };
    let rays: [SunViewRay; 4] = [corner(0), corner(1), corner(2), corner(3)];

    Self { rays, near: rays }
  }
}
