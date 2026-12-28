use xrf_math::{Vector2d, Vector3d};

use crate::object::decompile::geometry::source::ogf_corner::OgfCorner;

/// Gives a texture span back to a level triangle whose stored base coordinates collapsed to one point.
///
/// A surface mapped across hundreds of metres to a fraction of a texel, as vanilla pripyat's eastern plane, stores one
/// coordinate for every corner of a face, which xrLC's `Face::Verify` refuses. Such a triangle is mapped again by its
/// flattened positions to just over the least span, from its lowest coordinate, so it samples the texel the level drew.
/// The mapping ignores corner order, so a mirror maps alike and still folds.
pub(crate) struct CollapsedMapping;

impl CollapsedMapping {
  /// Least perimeter of a face's base coordinates, half a texel of a 4096 texture (`Face::Verify`).
  const LEAST_SPAN: f32 = 0.5 / 4096.0;

  /// Perimeter given to a collapsed face, twice the least so single-precision rounding keeps it over that.
  const SPREAD: f64 = 1.0 / 4096.0;

  /// Most doublings of the spread, for a coordinate so large that its rounding eats the span.
  const SPREAD_DOUBLINGS: usize = 16;

  /// Returns `triangle` with base coordinates spread where they span under xrLC's least.
  ///
  /// A triangle with a sufficient span, or with no area, is returned as it was.
  pub(crate) fn spread(triangle: [OgfCorner; 3]) -> [OgfCorner; 3] {
    if !Self::is_collapsed(&triangle) {
      return triangle;
    }

    let Some(flat) = Self::flatten(&triangle) else {
      return triangle;
    };
    let perimeter: f64 = (0..3)
      .map(|index| Self::get_flat_distance(flat[index], flat[(index + 1) % 3]))
      .sum();

    if !perimeter.is_normal() {
      return triangle;
    }

    let coordinates: [[f64; 2]; 3] = triangle.map(|corner| corner.texture_coordinate.to_array().map(f64::from));
    let lowest = |points: &[[f64; 2]; 3]| -> [f64; 2] {
      [0, 1].map(|axis| points.iter().map(|point| point[axis]).fold(f64::INFINITY, f64::min))
    };
    let (origin, base) = (lowest(&coordinates), lowest(&flat));
    let mut spread: f64 = Self::SPREAD;

    for _ in 0..Self::SPREAD_DOUBLINGS {
      let scale: f64 = spread / perimeter;
      let mapped: [OgfCorner; 3] = [0, 1, 2].map(|index| OgfCorner {
        texture_coordinate: Vector2d::new(
          (origin[0] + (flat[index][0] - base[0]) * scale) as f32,
          (origin[1] + (flat[index][1] - base[1]) * scale) as f32,
        ),
        ..triangle[index]
      });

      if !Self::is_collapsed(&mapped) {
        return mapped;
      }

      spread *= 2.0;
    }

    triangle
  }

  /// Returns whether xrLC refuses the base coordinates of `triangle`, their perimeter in single precision under half a
  /// texel of a 4096 texture (`Face::Verify`).
  fn is_collapsed(triangle: &[OgfCorner; 3]) -> bool {
    let distance = |first: &Vector2d, second: &Vector2d| {
      let (u, v) = (first.x - second.x, first.y - second.y);

      (u * u + v * v).sqrt()
    };
    let [a, b, c] = triangle.map(|corner| corner.texture_coordinate);
    let span: f32 = distance(&a, &b) + distance(&b, &c) + distance(&c, &a);

    span.is_nan() || span < Self::LEAST_SPAN
  }

  /// Returns the corners on the plane of the two axes the normal leans on least, or `None` for a triangle of no normal.
  ///
  /// The axis is chosen by size alone, so a mirror flattens alike.
  fn flatten(triangle: &[OgfCorner; 3]) -> Option<[[f64; 2]; 3]> {
    let [a, b, c] = triangle.map(|corner| corner.position);
    let normal: Vector3d = (&b - &a).cross(&(&c - &a));
    let leaning: [f32; 3] = [normal.x.abs(), normal.y.abs(), normal.z.abs()];
    let axis: usize = (0..3).max_by(|first, second| leaning[*first].total_cmp(&leaning[*second]))?;

    if !leaning[axis].is_normal() {
      return None;
    }

    let [first, second] = match axis {
      0 => [1, 2],
      1 => [0, 2],
      _ => [0, 1],
    };

    Some(triangle.map(|corner| {
      let position: [f32; 3] = [corner.position.x, corner.position.y, corner.position.z];

      [f64::from(position[first]), f64::from(position[second])]
    }))
  }

  /// Returns the distance between two flattened points.
  fn get_flat_distance(first: [f64; 2], second: [f64; 2]) -> f64 {
    (first[0] - second[0]).hypot(first[1] - second[1])
  }
}
