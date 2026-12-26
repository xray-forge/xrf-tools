use xrf_math::glam::Vec3;

/// Host-placed camera in engine space, with its lens.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldHostCamera {
  pub position: Vec3,
  /// View direction and up vector, unit vectors.
  pub forward: Vec3,
  pub up: Vec3,
  /// Vertical field of view in degrees, and near and far planes in metres.
  pub field_of_view: f32,
  pub near: f32,
  pub far: f32,
  /// Vertical field of view, in degrees, of the lens for first-person objects; `None` leaves them out.
  pub first_person_field_of_view: Option<f32>,
}

impl Default for WorldHostCamera {
  /// Returns a camera at the origin looking along engine `+z`, with the fly camera's lens.
  fn default() -> Self {
    Self {
      position: Vec3::ZERO,
      forward: Vec3::Z,
      up: Vec3::Y,
      field_of_view: 67.5,
      near: 0.2,
      far: 10_000.0,
      first_person_field_of_view: None,
    }
  }
}
