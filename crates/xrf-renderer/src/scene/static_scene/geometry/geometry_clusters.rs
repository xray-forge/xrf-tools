use std::cell::OnceCell;
use std::ops::Range;

use xrf_collections::HashMap;
use xrf_math::glam::{Vec3, Vec4};
use xrf_renderer_contract::{StaticMeshCluster, read_pods};
use xrf_visual::{SectorGeometry, VisualClusters};

use crate::scene::static_scene::geometry::static_geometry::StaticGeometry;

/// Clusters of a geometry, read once for every range cut from it.
///
/// Holds the packer's ranges and spheres. The indices and positions are read only when a range without clusters is
/// first cut.
pub(crate) struct GeometryClusters<'a> {
  geometry: &'a SectorGeometry,
  buffer: &'a [u8],
  ranges: Vec<[u32; 4]>,
  spheres: Vec<Vec4>,
  /// Clusters starting at each index, as positions in `ranges`, in order.
  starts: HashMap<u32, Vec<usize>>,
  vertices: OnceCell<(Vec<u32>, Vec<[f32; 3]>)>,
}

impl<'a> GeometryClusters<'a> {
  pub(crate) fn new(geometry: &'a SectorGeometry, buffer: &'a [u8]) -> Self {
    let ranges: Vec<[u32; 4]> = read_pods(buffer, &geometry.clusters.ranges);
    let mut starts: HashMap<u32, Vec<usize>> = HashMap::new();

    for (index, range) in ranges.iter().enumerate() {
      starts.entry(range[0]).or_default().push(index);
    }

    Self {
      geometry,
      buffer,
      spheres: read_pods(buffer, &geometry.clusters.spheres),
      ranges,
      starts,
      vertices: OnceCell::new(),
    }
  }

  /// Returns the clusters covering an index range.
  ///
  /// Uses the packer's clusters where they tile the range exactly, else cuts runs of `CLUSTER_TRIANGLES` with spheres
  /// from their vertices. Trailing indices that form no whole triangle are left out.
  pub(crate) fn cut(&self, start: u32, count: u32) -> Vec<StaticMeshCluster> {
    // A pack with fewer spheres than ranges is cut anew, like one without clusters.
    if let Some(run) = self.find_run(start, count)
      && let Some(run_spheres) = self.spheres.get(run.clone())
    {
      return self.ranges[run]
        .iter()
        .zip(run_spheres)
        .map(|(range, sphere)| StaticMeshCluster {
          first_index: range[0],
          triangles: range[1],
          sphere: *sphere,
        })
        .collect();
    }

    let (indices, positions) = self.vertices.get_or_init(|| {
      (
        read_pods(self.buffer, &self.geometry.indices),
        read_pods(self.buffer, &self.geometry.positions),
      )
    });
    let end: u32 = start.saturating_add(count - count % 3);

    (start..end)
      .step_by(StaticGeometry::CLUSTER_VERTICES as usize)
      .map(|first| {
        let triangles: u32 = ((end - first) / 3).min(StaticGeometry::CLUSTER_TRIANGLES);
        let taken: &[u32] = indices
          .get(first as usize..)
          .map_or(&[], |rest| &rest[..rest.len().min((triangles * 3) as usize)]);
        let points: Vec<Vec3> = taken
          .iter()
          .filter_map(|index| positions.get(*index as usize).copied().map(Vec3::from_array))
          .collect();

        StaticMeshCluster {
          first_index: first,
          triangles,
          sphere: Self::bound_points(&points),
        }
      })
      .collect()
  }

  /// Finds the clusters that tile the `count` indices at `start` exactly, as positions in `ranges`.
  fn find_run(&self, start: u32, count: u32) -> Option<Range<usize>> {
    VisualClusters::find_run(&self.ranges, self.starts.get(&start)?.iter().copied(), start, count)
  }

  /// Returns a sphere around every point, centred on their box.
  fn bound_points(points: &[Vec3]) -> Vec4 {
    let (low, high): (Vec3, Vec3) = points.iter().fold((Vec3::MAX, Vec3::MIN), |(low, high), point| {
      (low.min(*point), high.max(*point))
    });
    let center: Vec3 = (low + high) * 0.5;
    let radius: f32 = points.iter().map(|point| point.distance(center)).fold(0.0, f32::max);

    if points.is_empty() {
      Vec4::new(0.0, 0.0, 0.0, -1.0)
    } else {
      center.extend(radius)
    }
  }
}
