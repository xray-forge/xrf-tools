use crate::heightfield::walkable_cell::WalkableCell;
use crate::recast::outline_side::OutlineSide;
use crate::recast::outline_sides::OutlineSides;
use crate::tile::tile_cells::TileCells;
use crate::tile::tile_edge::TileEdge;
use crate::tile::tile_frame::TileFrame;
use crate::tile::tile_ground::TileGround;
use crate::tile::tile_mesh::TileMesh;
use crate::tile::tile_polygon::TilePolygon;
use crate::tile::tile_vertex::TileVertex;

/// Cells that are a region of their own, such as a narrow doorway. Recast outlines none of them.
pub(crate) struct LoneCells<'a> {
  ground: &'a TileGround<'a>,
  cells: Vec<usize>,
}

impl<'a> LoneCells<'a> {
  /// Finds the lone cells of `ground`.
  pub(crate) fn new(ground: &'a TileGround<'a>) -> Self {
    let is_lone = |cell: &usize| {
      let region: u16 = ground.get_region(*cell);

      ground.cells.is_inside(*cell)
        && (0..WalkableCell::DIRECTIONS.len())
          .filter_map(|direction| ground.get_link(*cell, direction))
          .all(|to| ground.get_region(to) != region)
    };

    Self {
      ground,
      cells: (0..ground.cells.get_count()).filter(is_lone).collect(),
    }
  }

  /// Adds the sides of each cell, whose polygons follow the first `count` ones.
  pub(crate) fn add_sides(&self, sides: &mut OutlineSides, count: usize) {
    for (polygon, cell) in (count as u32..).zip(&self.cells) {
      for direction in 0..WalkableCell::DIRECTIONS.len() {
        let side: OutlineSide = self.get_side(*cell, direction);

        sides.add(side, self.get_region_beyond(*cell, direction));
        sides.set_polygon(side, polygon);
      }
    }
  }

  /// Adds a square for each cell, joined to the polygons on the far side of `sides`.
  pub(crate) fn add_polygons(&self, frame: TileFrame<'_>, sides: &OutlineSides, mesh: &mut TileMesh) {
    for cell in &self.cells {
      let first: u32 = mesh.vertices.len() as u32;
      // The edge from each corner to the next lies toward the direction of the same place here.
      let directions: [usize; 4] = [0, 3, 2, 1];
      let vertices: [TileVertex; 4] = directions.map(|direction| {
        let corner: (u16, u16) = self.get_edge(*cell, direction).0;
        let height: Option<f32> = self
          .ground
          .get_height(self.ground.get_region(*cell), TileGround::get_corner(corner));

        frame.create_vertex(corner, height.unwrap_or_else(|| self.ground.cells.get_height(*cell)))
      });

      mesh.vertices.extend(vertices);
      mesh.polygons.push(TilePolygon {
        corners: (first..first + 4).collect(),
        edges: directions
          .iter()
          .map(|direction| self.create_edge(*cell, *direction, sides))
          .collect(),
        height_vertices: vertices
          .iter()
          .map(|vertex| vertex.get_position(frame.heightfield))
          .collect(),
        height_triangles: vec![[0, 1, 2], [0, 2, 3]],
      });
    }
  }

  /// Returns the far side of a cell's edge.
  fn create_edge(&self, cell: usize, direction: usize, sides: &OutlineSides) -> TileEdge {
    let Some(to) = self.ground.get_link(cell, direction) else {
      return TileEdge::Wall;
    };

    if !self.ground.cells.is_inside(to) {
      return TileEdge::Seam {
        cells: vec![Some(self.ground.get_index(cell))],
      };
    }

    sides
      .get_polygon_beyond(self.get_side(cell, direction), self.ground.get_region(to))
      .map_or(TileEdge::Wall, TileEdge::Polygon)
  }

  /// Returns the region a step leads to, or none beyond a wall.
  fn get_region_beyond(&self, cell: usize, direction: usize) -> u16 {
    self
      .ground
      .get_link(cell, direction)
      .map_or(OutlineSides::NO_REGION, |to| self.ground.get_region(to))
  }

  /// Returns the side of a cell's region in a direction.
  fn get_side(&self, cell: usize, direction: usize) -> OutlineSide {
    let (start, end) = self.get_edge(cell, direction);

    OutlineSide::new(self.ground.get_region(cell), start, end)
  }

  /// Returns the corners a cell's edge runs between, counter-clockwise, in columns and rows of the tile.
  fn get_edge(&self, cell: usize, direction: usize) -> ((u16, u16), (u16, u16)) {
    let (column, row) = self.ground.cells.get_place(cell);
    let (column, row): (u16, u16) = ((column - TileCells::BORDER) as u16, (row - TileCells::BORDER) as u16);

    match direction {
      0 => ((column, row + 1), (column, row)),
      1 => ((column + 1, row + 1), (column, row + 1)),
      2 => ((column + 1, row), (column + 1, row + 1)),
      _ => ((column, row), (column + 1, row)),
    }
  }
}
