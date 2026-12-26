use std::ops::Range;

use serde::Serialize;

use crate::data::visual::geometry::visual_section::VisualSection;

/// Clusters of a geometry, each culled and drawn on its own.
///
/// A cluster is a run of up to [`VisualClusters::MAX_TRIANGLES`] consecutive triangles in index order and never spans
/// two drawables.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VisualClusters {
  /// Four `u32` per cluster: its first index in the geometry, its triangle count, its drawable as an index into the
  /// level's visuals or [`VisualClusters::NO_DRAWABLE`], then padding.
  pub ranges: VisualSection,
  /// Four floats per cluster: the centre and radius of a sphere holding its vertices, in the space of the positions.
  pub spheres: VisualSection,
}

impl VisualClusters {
  /// Highest number of triangles in a cluster. Every cluster is drawn as this many, and those past its own count are
  /// discarded.
  pub const MAX_TRIANGLES: u32 = 128;
  /// `u32` words per cluster range.
  pub const RANGE_WORDS: usize = 4;
  /// Floats per cluster sphere.
  pub const SPHERE_FLOATS: usize = 4;
  /// Drawable value of a cluster cut from a mesh that several drawables share.
  pub const NO_DRAWABLE: u32 = u32::MAX;

  /// Finds the clusters cut from the run of `count` indices at `start`, as positions in `ranges`.
  ///
  /// `firsts` lists the positions of the clusters starting at `start`, in order. Returns `None` when no such run was
  /// cut, or when damaged data overflows `u32`.
  pub fn find_run(
    ranges: &[[u32; 4]],
    firsts: impl IntoIterator<Item = usize>,
    start: u32,
    count: u32,
  ) -> Option<Range<usize>> {
    let end: u32 = start.checked_add(count)?;

    // Detail levels of a progressive geometry overlap, so a cluster inside the run can belong to another level. The run
    // is the cluster at its start and those that each start where the previous one ends.
    firsts.into_iter().find_map(|first| {
      let mut at: u32 = start;

      for (index, range) in ranges.iter().enumerate().skip(first) {
        if range[0] != at {
          return None;
        }

        at = at.checked_add(range[1].checked_mul(3)?)?;

        if at == end {
          return Some(first..index + 1);
        }

        if at > end {
          return None;
        }
      }

      None
    })
  }
}
