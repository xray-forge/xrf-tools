use std::ops::{Add, AddAssign};

use xrf_math::glam::{DVec3, Vec3};

/// Weighted sum of squared distances to a set of planes (Garland and Heckbert, "Surface Simplification Using Quadric
/// Error Metrics", 1997).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct PlaneQuadric {
  /// Upper triangle of the symmetric matrix: `xx`, `xy`, `xz`, `yy`, `yz`, `zz`.
  squares: [f64; 6],
  linear: DVec3,
  constant: f64,
  /// Total weight of the planes.
  pub(crate) weight: f64,
}

impl PlaneQuadric {
  /// Creates the quadric of the plane through `point` square to the unit `normal`, by `weight`.
  pub(crate) fn of_plane(point: Vec3, normal: Vec3, weight: f32) -> Self {
    let [point, normal]: [DVec3; 2] = [point.as_dvec3(), normal.as_dvec3()];
    let weight: f64 = f64::from(weight);
    let offset: f64 = -normal.dot(point);
    let scaled: DVec3 = normal * weight;

    Self {
      squares: [
        scaled.x * normal.x,
        scaled.x * normal.y,
        scaled.x * normal.z,
        scaled.y * normal.y,
        scaled.y * normal.z,
        scaled.z * normal.z,
      ],
      linear: scaled * offset,
      constant: weight * offset * offset,
      weight,
    }
  }

  /// Returns the sum at `point`, raised to zero where rounding on the planes makes it negative.
  pub(crate) fn get_error(&self, point: Vec3) -> f64 {
    let point: DVec3 = point.as_dvec3();
    let [xx, xy, xz, yy, yz, zz] = self.squares;
    let product: DVec3 = DVec3::new(
      xx * point.x + xy * point.y + xz * point.z,
      xy * point.x + yy * point.y + yz * point.z,
      xz * point.x + yz * point.y + zz * point.z,
    );

    (product.dot(point) + 2.0 * self.linear.dot(point) + self.constant).max(0.0)
  }
}

impl Add for PlaneQuadric {
  type Output = Self;

  fn add(self, other: Self) -> Self {
    Self {
      squares: std::array::from_fn(|index| self.squares[index] + other.squares[index]),
      linear: self.linear + other.linear,
      constant: self.constant + other.constant,
      weight: self.weight + other.weight,
    }
  }
}

impl AddAssign for PlaneQuadric {
  fn add_assign(&mut self, other: Self) {
    *self = *self + other;
  }
}
