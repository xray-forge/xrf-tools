use xrf_math::glam::{Mat4, Vec3};

use crate::camera::camera_jumps::CameraJumps;
use crate::camera::camera_view::CameraView;

/// Camera place and lens of a viewport for this frame, before they are fitted to the viewport's shape.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraFrame {
  pub position: Vec3,
  /// Transform from the world into the camera's space.
  pub view: Mat4,
  /// Vertical field of view in degrees; `near` and `far` are the plane distances in metres.
  pub field_of_view: f32,
  pub near: f32,
  pub far: f32,
  /// Vertical field of view of the first-person lens in degrees; `None` leaves first-person places undrawn.
  pub first_person_field_of_view: Option<f32>,
  /// Counts of the camera's jumps, across which no reader measures motion.
  pub jumps: CameraJumps,
  /// Share the picture fades to black, from 0 for none to 1 for fully black.
  ///
  /// It travels with the camera, so a host covering a jump blacks out exactly the frame that draws the new place.
  pub fade: f32,
}

impl Default for CameraFrame {
  fn default() -> Self {
    Self {
      position: Vec3::ZERO,
      view: Mat4::IDENTITY,
      field_of_view: 60.0,
      near: 0.1,
      far: 1000.0,
      first_person_field_of_view: None,
      jumps: CameraJumps::default(),
      fade: 0.0,
    }
  }
}

impl CameraFrame {
  /// Returns the view through the lens at a viewport's aspect.
  ///
  /// The far plane is held to `far_limit`, but never closer than twice the near plane.
  pub fn to_view(self, aspect: f32, far_limit: f32) -> CameraView {
    CameraView::new(
      self.position,
      self.view,
      self.field_of_view,
      aspect,
      self.near,
      self.far.min(far_limit).max(self.near * 2.0),
    )
  }

  /// Returns the world position at which a first-person place at `eye`, in eye space, appears, or `None` without a
  /// first-person lens.
  ///
  /// It scales `x` and `y` by the ratio of the first-person lens's focal length to the camera's, as
  /// `camera_first_person_clip` does, and keeps the depth.
  pub fn place_first_person(&self, eye: Vec3) -> Option<Vec3> {
    let focal = |field_of_view: f32| -> f32 { 1.0 / (field_of_view.to_radians() * 0.5).tan() };
    let lens: f32 = self.first_person_field_of_view.filter(|it| *it > 0.0)?;
    let ratio: f32 = focal(lens) / focal(self.field_of_view);

    Some(
      self
        .view
        .inverse()
        .transform_point3(Vec3::new(eye.x * ratio, eye.y * ratio, eye.z)),
    )
  }
}
