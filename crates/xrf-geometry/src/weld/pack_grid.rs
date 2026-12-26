use xrf_math::{EPS_L, Vector3d};

/// The grid `VPack` finds packed vertices through: `cells + 1` cells along each axis over a box, as in xrLC's welds
/// (`CBuild::PreOptimize`, `CDB::CollectorPacked`) and the SDK's exports (`CSkeletonCollectorPacked`,
/// `CObjectOGFCollectorPacked`).
///
/// A packed vertex is filed under its own cell and the cells one [`Self::get_reach`] above it. A point looks in its own
/// cell only, in filing order, so the grid decides which near vertices it can meet.
///
/// The caller maps a point to its cell, since the engine's copies differ in that arithmetic and for a point outside the
/// box.
#[derive(Clone, Debug)]
pub struct PackGrid {
  /// Vertices filed under each cell, in filing order.
  cells: Vec<Vec<u32>>,
  /// Cells along each axis past the first.
  counts: [usize; 3],
}

impl PackGrid {
  /// Creates a grid of `counts` cells past the first along each axis.
  pub fn new(counts: [usize; 3]) -> Self {
    Self {
      cells: vec![Vec::new(); counts.iter().map(|count| count + 1).product()],
      counts,
    }
  }

  /// Returns the cells along each axis past the first.
  pub(crate) fn get_counts(&self) -> [usize; 3] {
    self.counts
  }

  /// Returns the distance above itself at which a vertex is filed again on each axis, over a box of `extent`: half a
  /// cell, at most `EPS_L`.
  pub fn get_reach(&self, extent: &Vector3d) -> Vector3d {
    let [x, y, z] = self.counts;
    let reach = |extent: f32, count: usize| (extent / count as f32 / 2.0).min(EPS_L);

    Vector3d::new(reach(extent.x, x), reach(extent.y, y), reach(extent.z, z))
  }

  /// Returns the vertices filed under `cell`, in filing order.
  pub fn get_filed(&self, cell: [usize; 3]) -> &[u32] {
    &self.cells[self.get_index(cell)]
  }

  /// Files `vertex` under `cell`, and under each cell that `above`, the cell one reach above it, crosses into: along
  /// each axis, then each pair, then all three, in `VPack`'s order.
  pub fn file(&mut self, vertex: u32, cell: [usize; 3], above: [usize; 3]) {
    let [x, y, z] = cell;
    let [x_above, y_above, z_above] = above;
    let home: usize = self.get_index(cell);

    self.cells[home].push(vertex);

    for (is_x, is_y, is_z) in [
      (true, false, false),
      (false, true, false),
      (false, false, true),
      (true, true, false),
      (true, false, true),
      (false, true, true),
      (true, true, true),
    ] {
      if (!is_x || x_above != x) && (!is_y || y_above != y) && (!is_z || z_above != z) {
        let filed: usize = self.get_index([
          if is_x { x_above } else { x },
          if is_y { y_above } else { y },
          if is_z { z_above } else { z },
        ]);

        self.cells[filed].push(vertex);
      }
    }
  }

  fn get_index(&self, [x, y, z]: [usize; 3]) -> usize {
    let [_, count_y, count_z] = self.counts;

    (x * (count_y + 1) + y) * (count_z + 1) + z
  }
}
