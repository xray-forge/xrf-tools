use xrf_math::glam::{Mat4, Vec3, Vec4};
use xrf_renderer_contract::CameraView;

/// Lens of first-person places. Like X-Ray's own hud projection and `rmNear`, it magnifies them over the camera's lens
/// and draws them in the nearest share of the depth range.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FirstPersonLens {
  /// Magnification over the camera's own lens.
  magnification: f32,
}

impl FirstPersonLens {
  /// Share of the depth range nearest the eye for first-person places, as `rmNear`'s viewport gives hud models.
  const DEPTH_SHARE: f32 = 0.02;

  /// Near plane in metres, X-Ray's `R_VIEWPORT_NEAR` for its hud projection.
  const NEAR: f32 = 0.005;

  /// Creates the lens for a vertical `field_of_view` in degrees, or `None` without one or for an orthographic `view`,
  /// which leaves first-person places out.
  pub(crate) fn of(view: &CameraView, field_of_view: Option<f32>) -> Option<Self> {
    let field_of_view: f32 = field_of_view.filter(|it| *it > 0.0 && !view.is_orthographic())?;
    let focal: f32 = 1.0 / (field_of_view.to_radians() * 0.5).tan();

    Some(Self {
      magnification: focal / view.projection.y_axis.y,
    })
  }

  /// Packs the lens as `Camera::first_person` in `shaders/common/camera.wgsl`.
  pub(crate) fn to_uniform(self) -> Vec4 {
    Vec4::new(self.magnification, Self::DEPTH_SHARE, Self::NEAR, 1.0)
  }

  /// Returns the device depth past which a surface is a first-person place.
  pub(crate) fn get_least_depth(self) -> f32 {
    1.0 - Self::DEPTH_SHARE
  }

  /// Returns the matrix from a first-person place's world position to clip space, matching `camera_first_person_world`
  /// followed by `camera_first_person_clip` in the shaders.
  pub(crate) fn get_view_projection(self, view: &CameraView) -> Mat4 {
    let magnified: Mat4 = Mat4::from_scale(Vec3::new(self.magnification, self.magnification, 1.0));
    let clip: Mat4 = view.projection * magnified * view.view;
    // The depth is linear in `w`, the distance, so it is still a row of the matrix.
    let depth: Vec4 = clip.row(3) * (1.0 - Self::DEPTH_SHARE) + Vec4::W * (Self::DEPTH_SHARE * Self::NEAR);

    Mat4::from_cols(clip.row(0), clip.row(1), depth, clip.row(3)).transpose()
  }
}
