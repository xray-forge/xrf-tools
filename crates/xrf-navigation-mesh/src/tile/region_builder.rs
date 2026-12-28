use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use crate::heightfield::walkable_cell::WalkableCell;
use crate::tile::tile_cells::TileCells;

/// Splits a tile's cells into regions whose outlines cut into polygons.
///
/// A region is linked ground that never lies over itself, holds no wall between two of its cells and has no hole.
/// Recast's own regions keep none of this where a doorway is one cell wide or floors lie over each other.
pub(crate) struct RegionBuilder<'a> {
  cells: &'a TileCells,
  /// Region of each cell, `None` in the border.
  regions: Vec<Option<u32>>,
  /// Cells of each region. A region joined to another is left empty.
  members: Vec<Vec<usize>>,
}

impl<'a> RegionBuilder<'a> {
  /// Direction back along a row, and to the row before.
  const BACK: usize = 0;
  const BELOW: usize = 3;
  /// Directions ahead along a row, and to the row after.
  const AHEAD: usize = 2;
  const ABOVE: usize = 1;

  /// Returns the region of each cell of `cells`, `None` in the border.
  pub(crate) fn build(cells: &'a TileCells) -> Vec<Option<u32>> {
    let mut builder: Self = Self {
      cells,
      regions: vec![None; cells.get_count()],
      members: vec![],
    };

    for row in TileCells::BORDER..TileCells::BORDER + TileCells::TILE_SIDE {
      builder.add_row(row);
    }

    builder.join_regions();

    builder.regions
  }

  /// Adds each run of linked cells of a row to the region under it, or starts a region with it.
  fn add_row(&mut self, row: u32) {
    let runs: Vec<Vec<usize>> = self.get_runs(row);
    let under: Vec<BTreeSet<u32>> = runs
      .iter()
      .map(|run| run.iter().filter_map(|cell| self.get_region_below(*cell)).collect())
      .collect();
    let mut uses: BTreeMap<u32, usize> = BTreeMap::new();

    for region in under.iter().flatten() {
      *uses.entry(*region).or_default() += 1;
    }

    for (run, under) in runs.into_iter().zip(under) {
      let only: Option<u32> = under.first().copied().filter(|_| under.len() == 1);
      let region: usize = match only {
        // Two runs on one region would fork it, and so could close a hole a few rows on.
        Some(region) if uses[&region] == 1 && self.is_run_on(&run, region) => region as usize,
        _ => {
          self.members.push(vec![]);
          self.members.len() - 1
        }
      };

      for cell in run {
        self.regions[cell] = Some(region as u32);
        self.members[region].push(cell);
      }
    }
  }

  /// Returns the runs of cells linked along a row of the tile.
  fn get_runs(&self, row: u32) -> Vec<Vec<usize>> {
    let mut runs: Vec<Vec<usize>> = vec![];

    for column in TileCells::BORDER..TileCells::BORDER + TileCells::TILE_SIDE {
      for cell in self.cells.get_column(column, row) {
        let back: Option<usize> = self.cells.get_link(cell, Self::BACK);

        match runs
          .iter_mut()
          .find(|run| back.is_some() && run.last().copied() == back)
        {
          Some(run) => run.push(cell),
          None => runs.push(vec![cell]),
        }
      }
    }

    runs
  }

  /// Returns the region of the cell a step to the row before leads to.
  fn get_region_below(&self, cell: usize) -> Option<u32> {
    self
      .cells
      .get_link(cell, Self::BELOW)
      .and_then(|below| self.regions[below])
  }

  /// Whether a run meets `region` along one stretch, with no wall between them.
  fn is_run_on(&self, run: &[usize], region: u32) -> bool {
    let is_met = |cell: &usize| self.get_region_below(*cell).is_some();
    let stretches: usize = run
      .chunk_by(|a, b| is_met(a) == is_met(b))
      .filter(|part| is_met(&part[0]))
      .count();
    let is_walled: bool = run.iter().filter(|cell| !is_met(cell)).any(|cell| {
      let (column, row) = self.cells.get_place(*cell);

      self
        .cells
        .get_column(column, row - 1)
        .any(|below| self.regions[below] == Some(region))
    });

    stretches == 1 && !is_walled
  }

  /// Joins neighbouring regions, those with the longest shared side first, while the whole stays one region.
  fn join_regions(&mut self) {
    let mut refused: BTreeSet<(u32, u32)> = BTreeSet::new();

    loop {
      let mut pairs: Vec<((u32, u32), u32)> = self
        .get_shared_sides()
        .into_iter()
        .filter(|(pair, _)| !refused.contains(pair))
        .collect();
      let mut joined: BTreeSet<u32> = BTreeSet::new();

      pairs.sort_by_key(|(pair, side)| (Reverse(*side), *pair));

      for ((first, second), _) in pairs {
        // The sides of a region joined in this round have changed.
        if joined.contains(&first) || joined.contains(&second) {
          continue;
        }

        if self.has_wall_or_overlap(first, second) || self.has_hole(first, second) {
          refused.insert((first, second));
          continue;
        }

        let moved: Vec<usize> = std::mem::take(&mut self.members[second as usize]);

        for cell in &moved {
          self.regions[*cell] = Some(first);
        }

        self.members[first as usize].extend(moved);
        refused.retain(|(a, b)| *a != first && *b != first);
        joined.extend([first, second]);
      }

      if joined.is_empty() {
        return;
      }
    }
  }

  /// Returns the number of cell sides each two linked regions share.
  fn get_shared_sides(&self) -> BTreeMap<(u32, u32), u32> {
    let mut sides: BTreeMap<(u32, u32), u32> = BTreeMap::new();

    for (cell, region) in self.regions.iter().enumerate() {
      for direction in [Self::ABOVE, Self::AHEAD] {
        let other: Option<u32> = self.cells.get_link(cell, direction).and_then(|to| self.regions[to]);

        if let (Some(region), Some(other)) = (*region, other)
          && region != other
        {
          *sides.entry((region.min(other), region.max(other))).or_default() += 1;
        }
      }
    }

    sides
  }

  /// Whether cells of two regions lie over each other, or side by side without a step between them.
  fn has_wall_or_overlap(&self, first: u32, second: u32) -> bool {
    // Every such pair has one cell of each region, so the smaller one's cells find them all.
    let (cells, other) = if self.members[first as usize].len() < self.members[second as usize].len() {
      (&self.members[first as usize], second)
    } else {
      (&self.members[second as usize], first)
    };

    cells.iter().any(|cell| {
      let (column, row) = self.cells.get_place(*cell);
      let is_overlapping: bool = self
        .cells
        .get_column(column, row)
        .any(|over| self.regions[over] == Some(other));

      is_overlapping
        || (0..WalkableCell::DIRECTIONS.len()).any(|direction| {
          // The border keeps a neighbour of a tile's cell within the cells held.
          let (columns, rows) = WalkableCell::DIRECTIONS[direction];
          let link: Option<usize> = self.cells.get_link(*cell, direction);

          self
            .cells
            .get_column(column.wrapping_add_signed(columns), row.wrapping_add_signed(rows))
            .any(|beside| self.regions[beside] == Some(other) && link != Some(beside))
        })
    })
  }

  /// Whether two regions joined would enclose ground of neither, by Euler's formula: cells less shared sides plus full
  /// squares of four is one for a piece without a hole.
  fn has_hole(&self, first: u32, second: u32) -> bool {
    let step = |cell: usize, direction: usize| {
      self
        .cells
        .get_link(cell, direction)
        .filter(|to| self.regions[*to] == Some(first) || self.regions[*to] == Some(second))
    };
    let mut pieces: i32 = 0;

    for cell in self.members[first as usize]
      .iter()
      .chain(&self.members[second as usize])
    {
      let above: Option<usize> = step(*cell, Self::ABOVE);
      let ahead: Option<usize> = step(*cell, Self::AHEAD);
      let across: Option<usize> = above.and_then(|above| step(above, Self::AHEAD));
      let is_square: bool = across.is_some() && across == ahead.and_then(|ahead| step(ahead, Self::ABOVE));

      pieces += 1 - i32::from(above.is_some()) - i32::from(ahead.is_some()) + i32::from(is_square);
    }

    pieces != 1
  }
}
