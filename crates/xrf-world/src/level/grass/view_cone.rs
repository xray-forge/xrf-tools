use xrf_math::glam::{Mat4, Vec3};
use xrf_renderer_contract::CameraFrame;

/// Camera view as a cone around the line of sight, used in place of the frustum of `CFrustum::testSphere`.
///
/// The world does not know a viewport's aspect ratio, so the cone covers the widest one; it keeps slightly more than
/// the frustum and never less.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ViewCone {
  apex: Vec3,
  axis: Vec3,
  /// Angle from the axis to the cone's side, in radians.
  half_angle: f32,
}

impl ViewCone {
  /// Widest supported aspect ratio, an ultrawide 21:9.
  const WIDEST_ASPECT: f32 = 21.0 / 9.0;

  /// Creates the cone of `camera`, in renderer space.
  pub(crate) fn of(camera: &CameraFrame) -> Self {
    let world: Mat4 = camera.view.inverse();
    let half_height: f32 = (camera.field_of_view.to_radians() * 0.5).tan();
    // The corner of the widest window is the farthest point from the line of sight.
    let half_diagonal: f32 = half_height * Self::WIDEST_ASPECT.hypot(1.0);

    Self {
      apex: camera.position,
      axis: world.transform_vector3(Vec3::NEG_Z).normalize_or(Vec3::NEG_Z),
      half_angle: half_diagonal.atan(),
    }
  }

  /// Returns whether any part of a sphere is inside the cone; `radius` is in metres.
  pub(crate) fn reaches(&self, centre: Vec3, radius: f32) -> bool {
    let offset: Vec3 = centre - self.apex;
    let distance: f32 = offset.length();

    if distance <= radius {
      return true;
    }

    let off_axis: f32 = offset.angle_between(self.axis);

    off_axis - (radius / distance).asin() <= self.half_angle
  }
}
