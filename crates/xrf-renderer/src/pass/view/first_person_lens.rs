use xrf_math::glam::{Mat4, Vec3, Vec4};
use xrf_renderer_contract::CameraView;

/// The lens a view draws first-person places through, as X-Ray draws hud models through their own projection and
/// `rmNear`: magnified over the camera's own lens, in the nearest share of the depth range.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FirstPersonLens {
  /// How far it magnifies a place over the camera's own lens.
  magnification: f32,
}

impl FirstPersonLens {
  /// The share of the depth range nearest the eye a first-person place draws in, the depth `rmNear`'s viewport gives
  /// hud models.
  const DEPTH_SHARE: f32 = 0.02;

  /// Its near plane in metres, `R_VIEWPORT_NEAR`, which X-Ray's hud projection is built with.
  const NEAR: f32 = 0.005;

  /// The lens of `field_of_view` vertical degrees over `view`'s own; none without one or where `view`'s has parallel
  /// rays, which leaves first-person places out.
  pub(crate) fn of(view: &CameraView, field_of_view: Option<f32>) -> Option<Self> {
    let field_of_view: f32 = field_of_view.filter(|it| *it > 0.0 && !view.is_orthographic())?;
    let focal: f32 = 1.0 / (field_of_view.to_radians() * 0.5).tan();

    Some(Self {
      magnification: focal / view.projection.y_axis.y,
    })
  }

  /// What `shaders/common/camera.wgsl` reads it as (`Camera::first_person`).
  pub(crate) fn to_uniform(self) -> Vec4 {
    Vec4::new(self.magnification, Self::DEPTH_SHARE, Self::NEAR, 1.0)
  }

  /// From a first-person place's true point in the world to where `view` draws it, as the shaders' camera does:
  /// `camera_first_person_world` of the point in the eye's space, then `camera_first_person_clip`.
  pub(crate) fn get_view_projection(self, view: &CameraView) -> Mat4 {
    let magnified: Mat4 = Mat4::from_scale(Vec3::new(self.magnification, self.magnification, 1.0));
    let clip: Mat4 = view.projection * magnified * view.view;
    // The depth is of `w`, the distance, and a constant alone, so a row of the matrix still.
    let depth: Vec4 = clip.row(3) * (1.0 - Self::DEPTH_SHARE) + Vec4::W * (Self::DEPTH_SHARE * Self::NEAR);

    Mat4::from_cols(clip.row(0), clip.row(1), depth, clip.row(3)).transpose()
  }
}
