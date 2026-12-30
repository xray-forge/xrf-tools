use serde::Serialize;
use xrf_math::{Aabb, Sphere, Vector3d};

/// Extent of a visual in renderer space, as a box and a sphere.
///
/// Use `convert_declared_bounds` for the engine-space bounds of an OGF header.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VisualBounds {
  pub bounding_box: Aabb,
  pub bounding_sphere: Sphere,
}

impl VisualBounds {
  /// Returns the extent of the positions that `indices` reach, or `None` when they reach none.
  pub(crate) fn from_indexed_positions(positions: &[[f32; 3]], indices: &[u16]) -> Option<Self> {
    Self::from_positions(
      indices
        .iter()
        .filter_map(|index| positions.get(*index as usize).copied().map(Vector3d::from)),
    )
  }

  /// Returns the extent of positions already in renderer space, or `None` when there are none.
  pub(crate) fn from_positions(positions: impl Iterator<Item = Vector3d> + Clone) -> Option<Self> {
    Aabb::from_points(positions.clone()).map(|bounding_box: Aabb| Self::from_box_and_positions(bounding_box, positions))
  }

  /// Merges two extents: the union of the boxes and a sphere around both spheres.
  pub(crate) fn merge(self, other: Self) -> Self {
    let bounding_box: Aabb = Aabb {
      min: self.bounding_box.min.min(&other.bounding_box.min),
      max: self.bounding_box.max.max(&other.bounding_box.max),
    };

    // Each sphere holds every vertex of its own submesh, so one grown to cover both holds the vertices of both.
    let center: Vector3d = bounding_box.get_center();
    let radius: f32 = center.distance(&self.bounding_sphere.center) + self.bounding_sphere.radius;
    let other_radius: f32 = center.distance(&other.bounding_sphere.center) + other.bounding_sphere.radius;

    Self {
      bounding_box,
      bounding_sphere: Sphere {
        center,
        radius: radius.max(other_radius),
      },
    }
  }

  /// Creates an extent whose sphere is centred on the box and reaches the farthest position, tighter than the box's
  /// own.
  fn from_box_and_positions(bounding_box: Aabb, positions: impl Iterator<Item = Vector3d>) -> Self {
    let center: Vector3d = bounding_box.get_center();
    let radius: f32 = positions.map(|position| center.distance(&position)).fold(0.0, f32::max);

    Self {
      bounding_box,
      bounding_sphere: Sphere { center, radius },
    }
  }
}
