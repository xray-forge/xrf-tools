use std::ops::Range;

use xrf_math::glam::{Vec3, Vec4};

use crate::model::static_vertex::StaticVertex;

/// Run of a mesh's triangles that is culled as one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StaticMeshCluster {
  /// First index of the run, in the mesh's indices.
  pub first_index: u32,
  pub triangles: u32,
  /// Bounding sphere, as centre and radius.
  pub sphere: Vec4,
}

impl StaticMeshCluster {
  /// Most triangles of a cluster. Each is drawn as this many, and those past its own count are discarded.
  pub const MAX_TRIANGLES: u32 = 128;

  /// Cuts a range of a mesh's `indices` into clusters of consecutive triangles, each in the sphere of its own vertices
  /// in `words`.
  ///
  /// Indices at the end that form no whole triangle are left out, and a range past the indices has no cluster.
  pub fn cut(words: &[u32], indices: &[u32], range: Range<u32>) -> Vec<Self> {
    let mut points: Vec<Vec3> = Vec::with_capacity(Self::MAX_TRIANGLES as usize * 3);
    let mut first_index: u32 = range.start;

    indices
      .get(range.start as usize..range.end as usize)
      .unwrap_or_default()
      .as_chunks::<3>()
      .0
      .chunks(Self::MAX_TRIANGLES as usize)
      .map(|run| {
        points.clear();
        points.extend(
          run
            .as_flattened()
            .iter()
            .filter_map(|index| StaticVertex::read_position(words, *index)),
        );

        let cluster: Self = Self {
          first_index,
          triangles: run.len() as u32,
          sphere: Self::bound_points(&points),
        };

        first_index += cluster.triangles * 3;

        cluster
      })
      .collect()
  }

  /// Returns the smaller of two spheres around the points, one centred on their box and the other Ritter's; zeros
  /// without points.
  fn bound_points(points: &[Vec3]) -> Vec4 {
    let Some(first) = points.first() else {
      return Vec4::ZERO;
    };
    let (low, high): (Vec3, Vec3) = points.iter().fold((*first, *first), |(low, high), point| {
      (low.min(*point), high.max(*point))
    });
    let center: Vec3 = low.midpoint(high);
    let boxed: Vec4 = center.extend(Self::get_reach(points, center));
    let grown: Vec4 = Self::bound_by_ritter(points, *first);

    if grown.w < boxed.w { grown } else { boxed }
  }

  /// Returns Ritter's sphere: it spans the point farthest from `first` and the point farthest from that, then grows
  /// over every point left outside.
  fn bound_by_ritter(points: &[Vec3], first: Vec3) -> Vec4 {
    let far: Vec3 = Self::find_farthest(points, first);
    let other: Vec3 = Self::find_farthest(points, far);
    let mut center: Vec3 = far.midpoint(other);
    let mut radius: f32 = far.distance(other) / 2.0;

    for point in points {
      let distance: f32 = point.distance(center);

      if distance > radius {
        let grown: f32 = f32::midpoint(radius, distance);

        center += (*point - center) * ((grown - radius) / distance);
        radius = grown;
      }
    }

    // Rounding while growing can leave a point just outside, so the radius is measured again.
    center.extend(Self::get_reach(points, center).max(radius))
  }

  /// Returns the point farthest from `from`, the last one on a tie.
  fn find_farthest(points: &[Vec3], from: Vec3) -> Vec3 {
    points
      .iter()
      .map(|point| (*point, point.distance(from)))
      .max_by(|(_, left), (_, right)| left.total_cmp(right))
      .map_or(from, |(point, _)| point)
  }

  /// Returns the distance from `center` to the farthest point.
  fn get_reach(points: &[Vec3], center: Vec3) -> f32 {
    points.iter().map(|point| point.distance(center)).fold(0.0, f32::max)
  }
}
