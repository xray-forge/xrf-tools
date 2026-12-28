use rerecast::{PolygonNavmesh, RegionId};
use xrf_math::glam::{Vec2, Vec3};

use crate::recast::outline_side::OutlineSide;
use crate::recast::outline_sides::OutlineSides;
use crate::recast::recast_field::RecastField;
use crate::recast::recast_mesh::RecastMesh;
use crate::recast::tile_mesher::TileMesher;
use crate::tile::tile_cells::TileCells;
use crate::tile::tile_edge::TileEdge;
use crate::tile::tile_frame::TileFrame;
use crate::tile::tile_ground::TileGround;
use crate::tile::tile_mesh::TileMesh;
use crate::tile::tile_polygon::TilePolygon;

/// Reads a tile's polygons from Recast's, with the ground's own heights and the way across each edge.
pub(crate) struct PolygonReader<'a> {
  frame: TileFrame<'a>,
  ground: &'a TileGround<'a>,
  recast: RecastMesh,
  /// Vertices of each polygon in Recast's order, clockwise.
  corners: Vec<Vec<u16>>,
}

impl<'a> PolygonReader<'a> {
  /// Creates a reader of `recast`, made of the regions of `ground`.
  pub(crate) fn new(frame: TileFrame<'a>, ground: &'a TileGround<'a>, recast: RecastMesh) -> Self {
    let corners: Vec<Vec<u16>> = recast
      .polygons
      .polygons
      .chunks_exact(usize::from(TileMesher::MAX_CORNERS))
      .take(recast.polygons.polygon_count())
      .map(|corners| {
        let corners = corners.iter().copied();

        corners
          .take_while(|corner| *corner != PolygonNavmesh::NO_INDEX)
          .collect()
      })
      .collect();
    let mut reader: Self = Self {
      frame,
      ground,
      recast,
      corners,
    };

    for polygon in 0..reader.corners.len() {
      for edge in 0..reader.corners[polygon].len() {
        reader
          .recast
          .sides
          .set_polygon(reader.get_side(polygon, edge), polygon as u32);
      }
    }

    reader
  }

  /// Returns the tile's polygons.
  pub(crate) fn read(&self) -> TileMesh {
    let mut mesh: TileMesh = TileMesh {
      vertices: self
        .recast
        .polygons
        .vertices
        .iter()
        .map(|vertex| {
          let height: f32 = self.frame.lowest + f32::from(vertex.y) * RecastField::HEIGHT_STEP;

          self.frame.create_vertex((vertex.x, vertex.z), height)
        })
        .collect(),
      polygons: (0..self.corners.len())
        .map(|polygon| self.read_polygon(polygon))
        .collect(),
    };

    for (polygon, corners) in self.corners.iter().enumerate() {
      for corner in corners {
        let place: Vec2 = TileGround::get_corner(self.get_corner(*corner));

        if let Some(height) = self.ground.get_height(self.get_region(polygon), place) {
          mesh.vertices[usize::from(*corner)].height = height;
        }
      }
    }

    mesh
  }

  /// Returns the sides of the outlines, with the polygon that took each.
  pub(crate) fn get_sides(&self) -> &OutlineSides {
    &self.recast.sides
  }

  /// Returns a polygon, wound the other way round.
  fn read_polygon(&self, polygon: usize) -> TilePolygon {
    let corners: &[u16] = &self.corners[polygon];
    let part = &self.recast.heights.meshes[polygon];
    let first_vertex: usize = part.base_vertex_index as usize;
    let first_triangle: usize = part.base_triangle_index as usize;
    let vertices = &self.recast.heights.vertices[first_vertex..first_vertex + part.vertex_count as usize];
    let triangles: &[[u8; 3]] =
      &self.recast.heights.triangles[first_triangle..first_triangle + part.triangle_count as usize];
    let mut edges: Vec<TileEdge> = (0..corners.len()).map(|edge| self.read_edge(polygon, edge)).collect();

    // The edge from each corner to the next turns with them.
    edges.reverse();
    edges.rotate_left(1);

    TilePolygon {
      corners: corners.iter().rev().copied().map(u32::from).collect(),
      edges,
      height_vertices: vertices
        .iter()
        .map(|vertex| self.get_position(polygon, [vertex.x, vertex.y, vertex.z]))
        .collect(),
      height_triangles: triangles.to_vec(),
    }
  }

  /// Returns the far side of the edge from a polygon's corner to the next.
  fn read_edge(&self, polygon: usize, edge: usize) -> TileEdge {
    let side: OutlineSide = self.get_side(polygon, edge);
    let beyond: Option<u16> = self.recast.sides.get_region_beyond(side);

    if beyond == Some(OutlineSides::NO_REGION) {
      return TileEdge::Wall;
    }

    if let Some(polygon) = beyond.and_then(|region| self.recast.sides.get_polygon_beyond(side, region)) {
      return TileEdge::Polygon(polygon);
    }

    // Between two polygons of one region, or on the tile's side.
    match self.recast.polygons.polygon_neighbors[polygon * usize::from(TileMesher::MAX_CORNERS) + edge] {
      PolygonNavmesh::NO_CONNECTION => TileEdge::Wall,
      neighbour if neighbour & RegionId::BORDER_REGION.bits() == 0 => TileEdge::Polygon(u32::from(neighbour)),
      _ => TileEdge::Seam {
        cells: self.get_seam_cells(side),
      },
    }
  }

  /// Returns the level's cells along an edge on the tile's side.
  fn get_seam_cells(&self, side: OutlineSide) -> Vec<Option<u32>> {
    let (low, high) = side.get_ends();
    let is_along_row: bool = low.1 == high.1;
    let last: u32 = TileCells::TILE_SIDE - 1;
    let mut before: Option<usize> = None;

    (0..u32::from(high.0.abs_diff(low.0).max(high.1.abs_diff(low.1))))
      .map(|step| {
        let (column, row): (u32, u32) = if is_along_row {
          (u32::from(low.0) + step, u32::from(low.1).min(last))
        } else {
          (u32::from(low.0).min(last), u32::from(low.1) + step)
        };

        // A straightened outline may cover a cell of another region, a step from the one before.
        before = self
          .ground
          .find_cell(side.get_region(), column + TileCells::BORDER, row + TileCells::BORDER)
          .or_else(|| before.and_then(|cell| self.ground.get_link(cell, if is_along_row { 2 } else { 1 })));

        before.map(|cell| self.ground.get_index(cell))
      })
      .collect()
  }

  /// Returns the outline side the edge from a polygon's corner to the next would be.
  fn get_side(&self, polygon: usize, edge: usize) -> OutlineSide {
    let corners: &[u16] = &self.corners[polygon];

    OutlineSide::new(
      self.get_region(polygon),
      self.get_corner(corners[edge]),
      self.get_corner(corners[(edge + 1) % corners.len()]),
    )
  }

  /// Returns the column and row of a vertex in the tile.
  fn get_corner(&self, vertex: u16) -> (u16, u16) {
    let vertex = self.recast.polygons.vertices[usize::from(vertex)];

    (vertex.x, vertex.z)
  }

  /// Returns the region a polygon is of.
  fn get_region(&self, polygon: usize) -> u16 {
    self.recast.polygons.regions[polygon].bits()
  }

  /// Returns the level's place of a vertex of a polygon's height triangles.
  fn get_position(&self, polygon: usize, [x, y, z]: [f32; 3]) -> Vec3 {
    let offset: Vec2 = Vec2::new(x, z);
    let place: Vec2 = offset / self.frame.heightfield.get_cell_size() + TileCells::BORDER as f32;
    let height: Option<f32> = self.ground.get_height(self.get_region(polygon), place);

    self.frame.get_position(offset, height.unwrap_or(self.frame.lowest + y))
  }
}
