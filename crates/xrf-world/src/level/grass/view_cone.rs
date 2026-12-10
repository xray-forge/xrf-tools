use xrf_math::glam::{Mat4, Vec3};
use xrf_renderer_contract::CameraFrame;

/// A camera's view as a cone about its line of sight, wide enough for the widest window the lens draws through: the
/// world knows no viewport's aspect, so it stands in for the view frustum `CFrustum::testSphere` tests, keeping a little
/// more than the frustum would and never less.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ViewCone {
  apex: Vec3,
  axis: Vec3,
  /// Radians from the axis to the cone's side.
  half_angle: f32,
}

impl ViewCone {
  /// The widest window a view is drawn into, width over height: an ultrawide 21:9.
  const WIDEST_ASPECT: f32 = 21.0 / 9.0;

  /// The cone `camera` sees through, in renderer space.
  pub(crate) fn of(camera: &CameraFrame) -> Self {
    let world: Mat4 = camera.view.inverse();
    let half_height: f32 = (camera.field_of_view.to_radians() * 0.5).tan();
    // The corner of the widest window, the farthest its view reaches from the line of sight.
    let half_diagonal: f32 = half_height * Self::WIDEST_ASPECT.hypot(1.0);

    Self {
      apex: camera.position,
      axis: world.transform_vector3(Vec3::NEG_Z).normalize_or(Vec3::NEG_Z),
      half_angle: half_diagonal.atan(),
    }
  }

  /// Whether any of a sphere at `centre` of `radius` metres falls within the cone.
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
