use xrf_math::EPS;
use xrf_math::glam::{Vec3, Vec3A, Vec3Swizzles};

use crate::ray::facing::Facing;
use crate::ray::ray::Ray;
use crate::ray::ray_crossing::RayCrossing;

/// A triangle by its three corners, in the engine's arithmetic.
///
/// - What: the corners are held a SIMD register wide, `x`, `y` and `z` a lane each and the fourth unused.
/// - Why: subtracting, scaling and crossing two vectors then takes one instruction where three numbers take three, and
///   the tracer does little else.
/// - Gain: packets of rays are traced about 1.15 times as fast, with the same bits: each lane's operations, and the
///   order a dot product sums in, are the scalar ones.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Triangle {
  pub corners: [Vec3A; 3],
}

impl Triangle {
  pub fn new(corners: [Vec3; 3]) -> Self {
    Self {
      corners: corners.map(Vec3A::from),
    }
  }

  /// Where a ray crosses the triangle within its range, from the sides `facing` names: `CDB::TestRayTri` as the
  /// engine's ray query runs it (`CDB::COLLIDER::_tri`), with that query's range test (`_prim`). A crossing whose
  /// determinant is under `EPS` (`-EPS` to `EPS` from either side) is none: the ray runs along the triangle's plane, or
  /// the triangle is too small to tell.
  pub fn cross(&self, ray: &Ray, facing: Facing) -> Option<RayCrossing> {
    let [first, second, third] = self.corners;
    let edge1: Vec3A = second - first;
    let edge2: Vec3A = third - first;
    let pvec: Vec3A = Self::cross_lanes(ray.direction, edge2);
    let det: f32 = edge1.dot(pvec);
    let tvec: Vec3A = ray.origin - first;

    let crossing: RayCrossing = match facing {
      Facing::Front => {
        if det < EPS {
          return None;
        }

        let u: f32 = tvec.dot(pvec);

        if !(0.0..=det).contains(&u) {
          return None;
        }

        let qvec: Vec3A = Self::cross_lanes(tvec, edge1);
        let v: f32 = ray.direction.dot(qvec);

        if v < 0.0 || u + v > det {
          return None;
        }

        let inverse: f32 = 1.0 / det;

        RayCrossing {
          distance: edge2.dot(qvec) * inverse,
          u: u * inverse,
          v: v * inverse,
        }
      }
      Facing::Both => {
        if det > -EPS && det < EPS {
          return None;
        }

        let inverse: f32 = 1.0 / det;
        let u: f32 = tvec.dot(pvec) * inverse;

        if !(0.0..=1.0).contains(&u) {
          return None;
        }

        let qvec: Vec3A = Self::cross_lanes(tvec, edge1);
        let v: f32 = ray.direction.dot(qvec) * inverse;

        if v < 0.0 || u + v > 1.0 {
          return None;
        }

        RayCrossing {
          distance: edge2.dot(qvec) * inverse,
          u,
          v,
        }
      }
    };

    ray.is_within(crossing.distance).then_some(crossing)
  }

  /// Whether the triangle overlaps the box centred at `center` reaching `half` along each axis, by the separating axis
  /// test (Akenine-Möller) as `CDB::COLLIDER`'s box query runs it under `OPT_FULL_TEST` (`box_collider::_tri`): the
  /// box's three axes, the triangle's plane, then the nine cross products of an axis with an edge. Touching counts.
  ///
  /// Each test rounds as the engine's does, so a triangle grazing the box gets its answer: an edge axis projects the
  /// two corners that differ on it (the third projects onto one of them), and the third edge is taken between the
  /// corners as given, not as moved to the box's centre.
  pub(crate) fn overlaps_box(&self, center: Vec3, half: Vec3) -> bool {
    let given: [Vec3; 3] = self.corners.map(Vec3::from);
    let [first, second, third] = given.map(|corner| corner - center);

    for axis in 0..3 {
      let [low, high] = Self::get_extent([first[axis], second[axis], third[axis]]);

      if low > half[axis] || high < -half[axis] {
        return false;
      }
    }

    let edge0: Vec3 = second - first;
    let edge1: Vec3 = third - second;

    if !Self::is_plane_reaching_box(edge0.cross(edge1), first, half) {
      return false;
    }

    let edge2: Vec3 = given[0] - given[2];

    !(Self::separates_along_x(edge0, [first, third], half)
      || Self::separates_along_y(edge0, [first, third], half)
      || Self::separates_along_z(edge0, [second, third], half)
      || Self::separates_along_x(edge1, [first, third], half)
      || Self::separates_along_y(edge1, [first, third], half)
      || Self::separates_along_z(edge1, [first, second], half)
      || Self::separates_along_x(edge2, [first, second], half)
      || Self::separates_along_y(edge2, [first, second], half)
      || Self::separates_along_z(edge2, [second, third], half))
  }

  /// `planeBoxOverlap`: whether the plane through `corner` square to `normal` passes between the box's corners nearest
  /// and furthest along it.
  fn is_plane_reaching_box(normal: Vec3, corner: Vec3, half: Vec3) -> bool {
    let offset: f32 = (-normal).dot(corner);
    let toward: Vec3 = Vec3::select(normal.cmpgt(Vec3::ZERO), half, -half);

    normal.dot(-toward) + offset <= 0.0 && normal.dot(toward) + offset >= 0.0
  }

  /// `AXISTEST_X*`: whether the cross product of the `x` axis with `edge` separates the two corners from the box.
  fn separates_along_x(edge: Vec3, corners: [Vec3; 2], half: Vec3) -> bool {
    Self::separates(
      corners.map(|corner| edge.z * corner.y - edge.y * corner.z),
      edge.z.abs() * half.y + edge.y.abs() * half.z,
    )
  }

  /// `AXISTEST_Y*`, as [`Self::separates_along_x`] for the `y` axis.
  fn separates_along_y(edge: Vec3, corners: [Vec3; 2], half: Vec3) -> bool {
    Self::separates(
      corners.map(|corner| edge.x * corner.z - edge.z * corner.x),
      edge.z.abs() * half.x + edge.x.abs() * half.z,
    )
  }

  /// `AXISTEST_Z*`, as [`Self::separates_along_x`] for the `z` axis.
  fn separates_along_z(edge: Vec3, corners: [Vec3; 2], half: Vec3) -> bool {
    Self::separates(
      corners.map(|corner| edge.y * corner.x - edge.x * corner.y),
      edge.y.abs() * half.x + edge.x.abs() * half.y,
    )
  }

  /// Whether projections lie wholly beyond the box's `radius` either side of its centre.
  fn separates([first, second]: [f32; 2], radius: f32) -> bool {
    let (low, high) = if first > second {
      (second, first)
    } else {
      (first, second)
    };

    low > radius || high < -radius
  }

  /// `Fvector::mknormal`: the unit normal of `(p1 - p0) x (p2 - p1)`, which points the way a front face's does, left as
  /// it is when too short to scale (`normalize_safe`).
  pub fn get_normal(&self) -> Vec3 {
    let [first, second, third] = self.corners.map(Vec3::from);
    let normal: Vec3 = (second - first).cross(third - second);
    let length_sqr: f32 = normal.length_squared();

    if length_sqr > f32::MIN_POSITIVE {
      normal * (1.0 / length_sqr).sqrt()
    } else {
      normal
    }
  }

  /// `a x b` rounded as the scalar `Fvector::crossproduct` rounds it, each product then the difference. glam's own
  /// `Vec3A::cross` fuses the subtraction into one rounding on NEON, which moves a crossing by a bit on ARM.
  fn cross_lanes(a: Vec3A, b: Vec3A) -> Vec3A {
    a.yzx() * b.zxy() - b.yzx() * a.zxy()
  }

  /// The least and the greatest of three values, `FINDMINMAX`.
  fn get_extent([first, second, third]: [f32; 3]) -> [f32; 2] {
    let (mut low, mut high) = (first, first);

    for value in [second, third] {
      if value < low {
        low = value;
      }

      if value > high {
        high = value;
      }
    }

    [low, high]
  }
}
