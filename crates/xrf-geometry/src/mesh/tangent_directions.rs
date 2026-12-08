use xrf_math::Vector3d;

/// The directions a texture's `u` and `v` run in across a surface: a vertex's tangent and binormal, or a face's before
/// they are smoothed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TangentDirections {
  pub tangent: Vector3d,
  pub binormal: Vector3d,
}

impl TangentDirections {
  /// Directions built from `normal` alone, for a vertex whose texture mapping gives it none, as the mender builds them:
  /// the axis further from the normal starts the basis.
  pub fn of_normal(normal: &Vector3d) -> Self {
    let start: Vector3d = if Vector3d::X.dot(normal) < Vector3d::Y.dot(normal) {
      Vector3d::X
    } else {
      Vector3d::Y
    };
    let tangent: Vector3d = normal.cross(&start);

    Self {
      tangent,
      binormal: normal.cross(&tangent),
    }
  }
}
