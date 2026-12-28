use rerecast::{BuildContoursFlags, CompactHeightfield, ContourSet, DetailNavmesh, PolygonNavmesh, RegionVertexId};
use xrf_error::XrfResult;

use crate::recast::lone_cells::LoneCells;
use crate::recast::outline_side::OutlineSide;
use crate::recast::outline_sides::OutlineSides;
use crate::recast::polygon_reader::PolygonReader;
use crate::recast::recast_field::RecastField;
use crate::recast::recast_mesh::RecastMesh;
use crate::tile::tile_cells::TileCells;
use crate::tile::tile_frame::TileFrame;
use crate::tile::tile_ground::TileGround;
use crate::tile::tile_mesh::TileMesh;

/// Cuts a tile's cells into polygons.
pub(crate) struct TileMesher<'a> {
  frame: TileFrame<'a>,
}

impl<'a> TileMesher<'a> {
  /// Most corners of a polygon.
  pub(crate) const MAX_CORNERS: u16 = 6;

  /// Cells an outline may stray from the cells' own. A wider one shuts doorways.
  const OUTLINE_ERROR: f32 = 0.5;
  /// Cells between two samples of the ground's height, and the metres it may differ from the triangles.
  const HEIGHT_SAMPLE_CELLS: f32 = 3.0;
  const HEIGHT_ERROR: f32 = 0.1;

  /// Creates a mesher of the tile at `frame`.
  pub(crate) fn new(frame: TileFrame<'a>) -> Self {
    Self { frame }
  }

  /// Builds the tile's polygons.
  ///
  /// # Errors
  ///
  /// Returns an error when the tile holds more floors, regions or corners than Recast counts.
  pub(crate) fn build(&self) -> XrfResult<TileMesh> {
    let cells: TileCells = TileCells::new(self.frame.heightfield, self.frame.column, self.frame.row)?;

    if !(0..cells.get_count()).any(|cell| cells.is_inside(cell)) {
      return Ok(TileMesh::default());
    }

    let regions: Vec<u16> = RecastField::get_regions(&self.frame, &cells)?;
    let ground: TileGround<'_> = TileGround::new(&cells, &regions);
    let lone_cells: LoneCells<'_> = LoneCells::new(&ground);
    let mut recast: RecastMesh = self.cut(&RecastField::create(&self.frame, &cells, &regions))?;

    lone_cells.add_sides(&mut recast.sides, recast.polygons.polygon_count());

    let reader: PolygonReader<'_> = PolygonReader::new(self.frame, &ground, recast);
    let mut mesh: TileMesh = reader.read();

    lone_cells.add_polygons(self.frame, reader.get_sides(), &mut mesh);

    Ok(mesh)
  }

  /// Cuts the regions of `field` into polygons and height triangles.
  fn cut(&self, field: &CompactHeightfield) -> XrfResult<RecastMesh> {
    let mut outlines: ContourSet = field.build_contours(Self::OUTLINE_ERROR, 0, BuildContoursFlags(0));
    let sides: OutlineSides = Self::get_sides(&outlines);

    // Recast drops a corner marked so, and with it the border of the two regions that share it. Seams match edges of
    // any length, so no corner on the tile's side has to go.
    for (_, marks) in outlines.contours.iter_mut().flat_map(|outline| &mut outline.vertices) {
      *marks &= !RegionVertexId::BORDER_VERTEX.bits();
    }

    let polygons: PolygonNavmesh = outlines
      .into_polygon_mesh(Self::MAX_CORNERS)
      .map_err(|error| self.frame.create_error(&error.to_string()))?;
    let heights: DetailNavmesh = DetailNavmesh::new(
      &polygons,
      field,
      Self::HEIGHT_SAMPLE_CELLS * self.frame.heightfield.get_cell_size(),
      Self::HEIGHT_ERROR,
    )
    .map_err(|error| self.frame.create_error(&error.to_string()))?;

    if heights.meshes.len() != polygons.polygon_count() {
      return Err(self.frame.create_error("some polygons have no heights"));
    }

    Ok(RecastMesh {
      polygons,
      heights,
      sides,
    })
  }

  /// Returns the sides of the outlines, with the region Recast marks beyond each.
  fn get_sides(outlines: &ContourSet) -> OutlineSides {
    let mut sides: OutlineSides = OutlineSides::default();

    for outline in &outlines.contours {
      let next = outline.vertices.iter().cycle().skip(1);

      for ((start, beyond), (end, _)) in outline.vertices.iter().zip(next) {
        let side: OutlineSide = OutlineSide::new(outline.region.bits(), (start.x, start.z), (end.x, end.z));

        sides.add(side, (beyond & RegionVertexId::REGION_MASK.bits()) as u16);
      }
    }

    sides
  }
}
