use xray_level::LevelVertexQuantizer;
use xrf_math::Vector3d;

/// Tangent and binormal of a face corner as xrLC stores them after its tangent-basis pass, `base_basis`.
///
/// Each has a byte a component, `x`, `y`, `z`, from `[-1, 1]` to `[0, 255]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GeometryBasis {
  pub tangent: [u8; 3],
  pub binormal: [u8; 3],
}

impl GeometryBasis {
  /// Basis of a vertex before any pass gives it one, `base_basis::set(0, 0, 0)`.
  pub(crate) const NONE: Self = Self {
    tangent: [127; 3],
    binormal: [127; 3],
  };

  /// Quantizes a mender's tangent and binormal (`base_basis::set`).
  pub(crate) fn of(tangent: &Vector3d, binormal: &Vector3d) -> Self {
    Self {
      tangent: Self::quantize(tangent),
      binormal: Self::quantize(binormal),
    }
  }

  /// Returns whether every component of both directions is within one step (`base_basis::similar`).
  pub(crate) fn is_similar(&self, other: &Self) -> bool {
    let within = |first: [u8; 3], second: [u8; 3]| (0..3).all(|axis| first[axis].abs_diff(second[axis]) <= 1);

    within(self.tangent, other.tangent) && within(self.binormal, other.binormal)
  }

  /// Returns a direction as a byte a component, normalized unless it is too short (`base_basis::set`).
  fn quantize(direction: &Vector3d) -> [u8; 3] {
    let length_squared: f32 = direction.x * direction.x + direction.y * direction.y + direction.z * direction.z;
    let normalized: Vector3d = if length_squared > f32::MIN_POSITIVE {
      let scale: f32 = (1.0 / length_squared).sqrt();

      Vector3d::new(direction.x * scale, direction.y * scale, direction.z * scale)
    } else {
      *direction
    };
    let [z, y, x, _] = LevelVertexQuantizer::get_direction(&normalized, 0);

    [x, y, z]
  }
}
