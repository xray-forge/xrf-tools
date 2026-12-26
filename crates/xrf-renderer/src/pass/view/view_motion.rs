use xrf_math::glam::Mat4;

/// Matrices for motion and reprojection: the unjittered view projections of this frame and the last, the last frame's
/// jittered one for reading its targets, and its view for first-person places.
///
/// On a first frame and on a cut the last frame's matrices are this frame's own.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ViewMotion {
  pub current: Mat4,
  pub previous: Mat4,
  pub jittered_previous: Mat4,
  pub view_previous: Mat4,
}

impl ViewMotion {
  /// Creates the motion of a camera that has not moved since its last frame.
  pub(crate) fn still(view: Mat4, current: Mat4, jittered: Mat4) -> Self {
    Self {
      current,
      previous: current,
      jittered_previous: jittered,
      view_previous: view,
    }
  }
}
