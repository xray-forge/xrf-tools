use rerecast::{Aabb3d, AreaType, CompactCell, CompactHeightfield, CompactSpan, RegionId};
use xrf_collections::HashMap;
use xrf_error::XrfResult;

use crate::heightfield::walkable_cell::WalkableCell;
use crate::tile::region_builder::RegionBuilder;
use crate::tile::tile_cells::TileCells;
use crate::tile::tile_frame::TileFrame;

/// Turns a tile's cells into Recast's compact heightfield.
pub(crate) struct RecastField;

impl RecastField {
  /// Metres of a step heights are rounded to. Recast joins corners two steps apart, so a larger one ties floors.
  pub(crate) const HEIGHT_STEP: f32 = 0.05;
  /// Most metres between the lowest and the highest cell, within Recast's 16 bits of steps.
  pub(crate) const MAX_HEIGHT: f32 = 3000.0;

  /// First id a region of cells takes; the least ones name the border's sides.
  const FIRST_REGION: u16 = 5;

  /// Returns the id Recast knows each cell's region by.
  ///
  /// # Errors
  ///
  /// Returns an error when the tile has more regions than ids.
  pub(crate) fn get_regions(frame: &TileFrame<'_>, cells: &TileCells) -> XrfResult<Vec<u16>> {
    let mut ids: HashMap<u32, u16> = HashMap::default();
    let regions: Vec<u16> = RegionBuilder::build(cells)
      .into_iter()
      .enumerate()
      .map(|(cell, region)| {
        let next: u16 = Self::FIRST_REGION + ids.len() as u16;

        region.map_or_else(
          || Self::get_border_id(cells.get_place(cell)),
          |region| *ids.entry(region).or_insert(next),
        )
      })
      .collect();

    if ids.len() > usize::from(RegionId::BORDER_REGION.bits() - Self::FIRST_REGION) {
      return Err(frame.create_error("too many regions"));
    }

    Ok(regions)
  }

  /// Turns the cells and their regions into Recast's heightfield, its corner at the tile's own.
  pub(crate) fn create(frame: &TileFrame<'_>, cells: &TileCells, regions: &[u16]) -> CompactHeightfield {
    let border: f32 = TileCells::BORDER as f32 * frame.heightfield.get_cell_size();
    let end: f32 = (TileCells::BORDER + TileCells::TILE_SIDE) as f32 * frame.heightfield.get_cell_size();
    let inside = regions
      .iter()
      .filter(|region| **region < RegionId::BORDER_REGION.bits());
    let mut field: CompactHeightfield = CompactHeightfield {
      width: TileCells::SIDE as u16,
      height: TileCells::SIDE as u16,
      border_size: TileCells::BORDER as u16,
      max_region: RegionId(inside.max().map_or(0, |last| last + 1)),
      walkable_height: 1,
      walkable_climb: 1,
      aabb: Aabb3d {
        min: [-border, 0.0, -border].into(),
        max: [end, Self::MAX_HEIGHT, end].into(),
      },
      cell_size: frame.heightfield.get_cell_size(),
      cell_height: Self::HEIGHT_STEP,
      areas: vec![AreaType::DEFAULT_WALKABLE; cells.get_count()],
      spans: regions
        .iter()
        .enumerate()
        .map(|(cell, region)| Self::create_span(cells, cell, RegionId(*region), frame.lowest))
        .collect(),
      ..Default::default()
    };

    for row in 0..TileCells::SIDE {
      for column in 0..TileCells::SIDE {
        let mut cell: CompactCell = CompactCell::default();

        cell.set_index(cells.get_column(column, row).start as u32);
        cell.set_count(cells.get_column(column, row).len() as u8);
        field.cells.push(cell);
      }
    }

    field
  }

  /// Creates Recast's record of a cell.
  fn create_span(cells: &TileCells, cell: usize, region: RegionId, lowest: f32) -> CompactSpan {
    let (column, row) = cells.get_place(cell);
    let mut span: CompactSpan = CompactSpan {
      y: ((cells.get_height(cell) - lowest) / Self::HEIGHT_STEP).round() as u16,
      region,
      data: 0,
    };

    span.set_height(u8::MAX);

    for (direction, (columns, rows)) in WalkableCell::DIRECTIONS.into_iter().enumerate() {
      let floor: Option<u8> = cells.get_link(cell, direction).map(|to| {
        let column: u32 = column.wrapping_add_signed(columns);
        let row: u32 = row.wrapping_add_signed(rows);

        (to - cells.get_column(column, row).start) as u8
      });

      span.set_con(direction as u8, floor);
    }

    span
  }

  /// Returns the region id of a border's cell, one for each side.
  fn get_border_id((column, row): (u32, u32)) -> u16 {
    let last: u32 = TileCells::BORDER + TileCells::TILE_SIDE;
    let side: u16 = if row < TileCells::BORDER {
      3
    } else if row >= last {
      4
    } else if column < TileCells::BORDER {
      1
    } else {
      2
    };

    RegionId::BORDER_REGION.bits() | side
  }
}
