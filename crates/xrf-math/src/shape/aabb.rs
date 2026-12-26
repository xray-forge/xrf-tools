use std::borrow::Borrow;

use serde::{Deserialize, Serialize};
use xrf_chunk::{ChunkFieldReadWrite, ChunkFieldReader, ChunkFieldWriter};
use xrf_error::XrfResult;

use crate::affine_3d::Affine3d;
use crate::matrix_4x4::Matrix4x4;
use crate::shape::sphere::Sphere;
use crate::vector_3d::Vector3d;

/// Axis-aligned box, the engine's `Fbox`: its lowest and highest corners.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Aabb {
  pub min: Vector3d,
  pub max: Vector3d,
}

impl Aabb {
  /// Size of two corners of three `f32`s.
  pub const SERIALIZED_SIZE: u64 = 24;

  /// Creates the box around the points, or returns `None` for no points, where the engine leaves an inverted box.
  pub fn from_points<P: Borrow<Vector3d>>(points: impl IntoIterator<Item = P>) -> Option<Self> {
    let mut points = points.into_iter();
    let mut bounds: Self = Self::of_point(points.next()?.borrow());

    for point in points {
      bounds.include_point(point.borrow());
    }

    Some(bounds)
  }

  /// Creates a box with both corners at `point`.
  pub fn of_point(point: &Vector3d) -> Self {
    Self {
      min: *point,
      max: *point,
    }
  }

  /// Grows the box to hold a point, as `Fbox::modify`.
  ///
  /// A side moves only when the point lies strictly beyond it, so a zero of the other sign leaves it unchanged.
  pub fn include_point(&mut self, point: &Vector3d) {
    self.include_box(&Self::of_point(point));
  }

  /// Grows the box to hold another, as [`Self::merge`].
  pub fn include_box(&mut self, other: &Self) {
    *self = self.merge(other);
  }

  /// Returns the box around this one and `other`, as `Fbox::merge`.
  ///
  /// Where two sides are equal this box's is kept, as with the engine's `std::min` and `std::max`.
  pub fn merge(&self, other: &Self) -> Self {
    let lower = |own: f32, other: f32| if other < own { other } else { own };
    let higher = |own: f32, other: f32| if own < other { other } else { own };

    Self {
      min: Vector3d::new(
        lower(self.min.x, other.min.x),
        lower(self.min.y, other.min.y),
        lower(self.min.z, other.min.z),
      ),
      max: Vector3d::new(
        higher(self.max.x, other.max.x),
        higher(self.max.y, other.max.y),
        higher(self.max.z, other.max.z),
      ),
    }
  }

  /// Returns the box around this one placed by `matrix`, as `Fbox::xform`.
  ///
  /// It places the lowest corner, then adds each placed edge to the side its sign selects, a negative zero to the
  /// lowest.
  pub fn transform(&self, matrix: &Matrix4x4) -> Self {
    let size: Vector3d = self.get_size();
    let affine: Affine3d = matrix.to_affine();
    let mut placed: Self = Self::of_point(&matrix.transform_point(&self.min));

    for edge in [
      &affine.x_axis * size.x,
      &affine.y_axis * size.y,
      &affine.z_axis * size.z,
    ] {
      Self::add_edge(&mut placed.min.x, &mut placed.max.x, edge.x);
      Self::add_edge(&mut placed.min.y, &mut placed.max.y, edge.y);
      Self::add_edge(&mut placed.min.z, &mut placed.max.z, edge.z);
    }

    placed
  }

  /// Adds a placed edge's component to the side its sign selects, as `Fbox::xform` tests `negative()`.
  ///
  /// The other side gets `-0.0`, which leaves any value unchanged, so the sum matches the engine's without a branch.
  #[inline]
  fn add_edge(min: &mut f32, max: &mut f32, value: f32) {
    let negative: bool = value.is_sign_negative();

    *min += if negative { value } else { -0.0 };
    *max += if negative { -0.0 } else { value };
  }

  /// Returns the size along each axis, as `Fbox::getsize`.
  pub fn get_size(&self) -> Vector3d {
    &self.max - &self.min
  }

  /// Returns the centre, as `Fbox::getcenter`.
  pub fn get_center(&self) -> Vector3d {
    self.min.midpoint(&self.max)
  }

  /// Returns the sphere through the corners about the centre, as `Fbox::getsphere`.
  pub fn get_bounding_sphere(&self) -> Sphere {
    let center: Vector3d = self.get_center();

    Sphere {
      radius: center.distance(&self.max),
      center,
    }
  }
}

/// Stored as the lowest corner, then the highest.
impl ChunkFieldReadWrite for Aabb {
  #[inline]
  fn read_fields<R: ChunkFieldReader>(reader: &mut R) -> XrfResult<Self> {
    Ok(Self {
      min: reader.read_xr()?,
      max: reader.read_xr()?,
    })
  }

  #[inline]
  fn write_fields<W: ChunkFieldWriter>(&self, writer: &mut W) -> XrfResult {
    writer.write_xr(&self.min)?;
    writer.write_xr(&self.max)
  }
}

#[cfg(test)]
mod tests {
  use crate::affine_3d::Affine3d;
  use crate::matrix_4x4::Matrix4x4;
  use crate::shape::aabb::Aabb;
  use crate::shape::sphere::Sphere;
  use crate::vector_3d::Vector3d;

  #[test]
  fn holds_every_point_and_nothing_for_none() {
    let points: [Vector3d; 3] = [
      Vector3d::new(1.0, -2.0, 3.0),
      Vector3d::new(-1.0, 5.0, 3.0),
      Vector3d::new(0.0, 0.0, -4.0),
    ];

    assert_eq!(
      Aabb::from_points(points),
      Some(Aabb {
        min: Vector3d::new(-1.0, -2.0, -4.0),
        max: Vector3d::new(1.0, 5.0, 3.0),
      })
    );
    assert_eq!(Aabb::from_points(Vec::<Vector3d>::new()), None);
  }

  #[test]
  fn grows_from_one_point_to_hold_each_point_it_is_given() {
    let mut bounds: Aabb = Aabb::of_point(&Vector3d::new(1.0, 1.0, 1.0));

    bounds.include_point(&Vector3d::new(-2.0, 3.0, 0.5));

    assert_eq!(
      bounds,
      Aabb {
        min: Vector3d::new(-2.0, 1.0, 0.5),
        max: Vector3d::new(1.0, 3.0, 1.0),
      }
    );
  }

  // `Fbox::invalidate` leaves an inverted box.
  #[test]
  fn merges_an_inverted_box_as_nothing() {
    let bounds: Aabb = Aabb {
      min: Vector3d::new(-1.0, -1.0, -1.0),
      max: Vector3d::new(1.0, 1.0, 1.0),
    };
    let invalid: Aabb = Aabb {
      min: Vector3d::new(f32::MAX, f32::MAX, f32::MAX),
      max: Vector3d::new(-f32::MAX, -f32::MAX, -f32::MAX),
    };

    assert_eq!(bounds.merge(&invalid), bounds);
    assert_eq!(invalid.merge(&bounds), bounds);
  }

  #[test]
  fn keeps_a_side_a_zero_of_the_other_sign_reaches() {
    let mut bounds: Aabb = Aabb::of_point(&Vector3d::ZERO);

    bounds.include_point(&Vector3d::new(-0.0, -0.0, -0.0));
    bounds.include_box(&Aabb::of_point(&Vector3d::new(-0.0, 2.0, -0.0)));

    assert!(bounds.min.x.is_sign_positive() && bounds.max.z.is_sign_positive());
    assert_eq!(bounds.max.y, 2.0);
  }

  #[test]
  fn holds_a_box_turned_and_moved_by_a_matrix() {
    // A quarter turn about `y` takes `x` onto `-z`, so the box's `x` edge grows the placed box's lowest `z`.
    let matrix: Matrix4x4 = Matrix4x4::from(&Affine3d {
      x_axis: Vector3d::new(0.0, 0.0, -1.0),
      y_axis: Vector3d::Y,
      z_axis: Vector3d::X,
      translation: Vector3d::new(10.0, 0.0, 0.0),
    });
    let bounds: Aabb = Aabb {
      min: Vector3d::new(-1.0, -2.0, -3.0),
      max: Vector3d::new(1.0, 2.0, 3.0),
    };

    assert_eq!(
      bounds.transform(&matrix),
      Aabb {
        min: Vector3d::new(7.0, -2.0, -1.0),
        max: Vector3d::new(13.0, 2.0, 1.0),
      }
    );
  }

  #[test]
  fn measures_its_size_middle_and_the_sphere_through_its_corners() {
    let bounds: Aabb = Aabb {
      min: Vector3d::new(-1.0, -2.0, -3.0),
      max: Vector3d::new(1.0, 2.0, 3.0),
    };

    assert_eq!(bounds.get_size(), Vector3d::new(2.0, 4.0, 6.0));
    assert_eq!(bounds.get_center(), Vector3d::ZERO);
    assert_eq!(
      bounds.get_bounding_sphere(),
      Sphere {
        center: Vector3d::ZERO,
        radius: 14.0_f32.sqrt(),
      }
    );
  }
}
