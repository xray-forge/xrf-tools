use xrf_math::glam::{Mat4, Vec3};

use crate::camera::camera_jumps::CameraJumps;
use crate::camera::camera_view::CameraView;

/// Where a viewport's camera stands this frame and what its lens is, as the world's controller left it; the renderer
/// fits it to the viewport's shape.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraFrame {
  pub position: Vec3,
  /// From the world into the camera's space.
  pub view: Mat4,
  /// The lens: vertical field of view in degrees, and the near and far planes.
  pub field_of_view: f32,
  pub near: f32,
  pub far: f32,
  /// The first-person lens's vertical field of view in degrees, which first-person places are drawn through; none
  /// leaves them out.
  pub first_person_field_of_view: Option<f32>,
  /// The jumps it made to stand here, which no reader measures motion across: what it last saw of them against these.
  pub jumps: CameraJumps,
  /// How far the picture this camera draws fades to black, from 0 for none to 1 whole, as its host covers a jump: it
  /// rides the frame that draws the camera, so the frame drawing the new place is the one blacked out.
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
  /// The view through the lens at a viewport's aspect, its far plane no farther than `far_limit` and past the near one.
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

  /// Where in the world a first-person place at `eye` in eye space shows: its `x` and `y` magnified by the ratio of the
  /// first-person lens's focal length to the camera's, as `camera_first_person_clip` draws it, at its own depth. None
  /// without a first-person lens.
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
