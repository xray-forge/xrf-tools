use crate::grass::grass_slot_hit::GrassSlotHit;

/// Collision triangles of every cell, stored in one run.
pub(crate) struct GrassBins {
  /// Start of each cell's triangles in `faces`, followed by the end of the last cell's.
  pub starts: Vec<u32>,
  pub faces: Vec<u32>,
}

impl GrassBins {
  /// Groups the hits of every block by cell, keeping their order within a cell.
  pub(crate) fn of(cells: usize, blocks: &[Vec<GrassSlotHit>]) -> Self {
    let mut starts: Vec<u32> = vec![0; cells + 1];

    for hit in blocks.iter().flatten() {
      starts[hit.cell + 1] += 1;
    }

    let mut total: u32 = 0;

    for start in &mut starts {
      total += *start;
      *start = total;
    }

    let mut next: Vec<u32> = starts.clone();
    let mut faces: Vec<u32> = vec![0; total as usize];

    for hit in blocks.iter().flatten() {
      let at: &mut u32 = &mut next[hit.cell];

      faces[*at as usize] = hit.face;
      *at += 1;
    }

    Self { starts, faces }
  }

  /// Returns how many cells have a triangle.
  pub(crate) fn count_filled(&self) -> usize {
    self
      .starts
      .array_windows::<2>()
      .filter(|[start, end]| start != end)
      .count()
  }
}
