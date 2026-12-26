use xrf_math::Vector3d;

/// Directions of a texture's `u` and `v` across a surface: a vertex's tangent and binormal, or a face's before
/// smoothing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TangentDirections {
  pub tangent: Vector3d,
  pub binormal: Vector3d,
}

impl TangentDirections {
  /// Builds directions from `normal` alone, for a vertex without a usable texture mapping. As in the mender, the axis
  /// further from the normal starts the basis.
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
