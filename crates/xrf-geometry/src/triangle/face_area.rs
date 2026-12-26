use xrf_math::{EPS, Vector3d};

/// A face's area as the Level Editor's build and xrLC measure it before refusing a face: `CalcArea`, Heron's formula
/// over the edges in single precision.
pub struct FaceArea;

impl FaceArea {
  /// Returns the area of the triangle `corners`, or `NaN` where rounding makes the product under the root negative.
  pub fn of([a, b, c]: &[Vector3d; 3]) -> f32 {
    let (first, second, third) = (a.distance(b), a.distance(c), b.distance(c));
    let half: f32 = (first + second + third) / 2.0;

    (half * (half - first) * (half - second) * (half - third)).sqrt()
  }

  /// Returns whether the build and xrLC keep the face: its area is a number, no less than [`EPS`].
  pub fn is_enough(corners: &[Vector3d; 3]) -> bool {
    let area: f32 = Self::of(corners);

    area.is_finite() && area >= EPS
  }
}
