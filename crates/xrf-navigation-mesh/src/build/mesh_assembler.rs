use xrf_error::{XrfError, XrfResult};
use xrf_math::glam::Vec3;

use crate::build::polygon_entries::PolygonEntries;
use crate::cluster::navigation_clusters::NavigationClusters;
use crate::heightfield::walkable_cell::WalkableCell;
use crate::heightfield::walkable_heightfield::WalkableHeightfield;
use crate::mesh::navigation_islands::NavigationIslands;
use crate::mesh::navigation_link::NavigationLink;
use crate::mesh::navigation_link_kind::NavigationLinkKind;
use crate::mesh::navigation_mesh::NavigationMesh;
use crate::mesh::navigation_polygon_id::NavigationPolygonId;
use crate::mesh::navigation_portal::NavigationPortal;
use crate::mesh::polygon_bounds::PolygonBounds;
use crate::mesh::polygon_starts::PolygonStarts;
use crate::mesh::portal_corners::PortalCorners;
use crate::seam::seam_edge::SeamEdge;
use crate::seam::seam_end::SeamEnd;
use crate::seam::seam_place::SeamPlace;
use crate::seam::tile_seams::TileSeams;
use crate::tile::tile_cells::TileCells;
use crate::tile::tile_edge::TileEdge;
use crate::tile::tile_mesh::TileMesh;

/// Joins the tiles of a level into one mesh.
pub(crate) struct MeshAssembler<'a> {
  heightfield: &'a WalkableHeightfield,
  mesh: NavigationMesh,
  portals: PolygonEntries<NavigationPortal>,
  seams: TileSeams,
}

impl<'a> MeshAssembler<'a> {
  /// Creates an assembler of the tiles of `heightfield`.
  pub(crate) fn new(heightfield: &'a WalkableHeightfield) -> Self {
    Self {
      heightfield,
      mesh: NavigationMesh {
        corner: heightfield.get_corner(),
        tile_size: TileCells::TILE_SIDE as f32 * heightfield.get_cell_size(),
        tile_columns: heightfield.get_columns().div_ceil(TileCells::TILE_SIDE),
        tile_starts: vec![0],
        polygon_starts: vec![PolygonStarts::default()],
        vertices: vec![],
        corners: vec![],
        portals: vec![],
        links: vec![],
        height_vertices: vec![],
        height_triangles: vec![],
        islands: NavigationIslands::default(),
        clusters: NavigationClusters::default(),
        portal_corners: PortalCorners::default(),
        bounds: Vec::new(),
      },
      portals: PolygonEntries::new(),
      seams: TileSeams::default(),
    }
  }

  /// Joins `tiles`, given row by row.
  ///
  /// # Errors
  ///
  /// Returns an error when a link starts or ends off the mesh.
  pub(crate) fn assemble(mut self, tiles: Vec<TileMesh>) -> XrfResult<NavigationMesh> {
    for tile in tiles {
      self.add_tile(tile);
    }

    self.seams.join(self.heightfield, &mut self.portals);

    self.mesh.bounds = PolygonBounds::find_all(&self.mesh);

    let mut links: PolygonEntries<NavigationLink> = self.get_links()?;

    self.portals.sort();
    links.sort();

    for (polygon, starts) in self.mesh.polygon_starts.iter_mut().enumerate() {
      starts.portal = self.portals.get_start(polygon);
      starts.link = links.get_start(polygon);
    }

    self.mesh.portals = self.portals.into_entries();
    self.mesh.links = links.into_entries();

    Ok(self.mesh.with_derived())
  }

  /// Adds the polygons of the next tile.
  fn add_tile(&mut self, tile: TileMesh) {
    let first_polygon: u32 = self.mesh.get_polygon_count() as u32;
    let first_vertex: u32 = self.mesh.vertices.len() as u32;
    let heightfield: &WalkableHeightfield = self.heightfield;

    self
      .mesh
      .vertices
      .extend(tile.vertices.iter().map(|vertex| vertex.get_position(heightfield)));

    for polygon in tile.polygons {
      let id: NavigationPolygonId = NavigationPolygonId::of_index(self.mesh.get_polygon_count() as u32);

      for (edge, far_side) in polygon.edges.into_iter().enumerate() {
        let start: u32 = polygon.corners[edge];
        let end: u32 = polygon.corners[(edge + 1) % polygon.corners.len()];

        match far_side {
          TileEdge::Wall => {}
          TileEdge::Polygon(neighbour) => self.portals.add(
            id,
            NavigationPortal {
              polygon: NavigationPolygonId::of_index(first_polygon + neighbour),
              left: first_vertex + end,
              right: first_vertex + start,
            },
          ),
          TileEdge::Seam { cells } => {
            let place: SeamPlace = SeamPlace::of_edge(&tile.vertices[start as usize], &tile.vertices[end as usize]);
            let ends: [SeamEnd; 2] = [start, end].map(|vertex| SeamEnd {
              along: place.get_along(&tile.vertices[vertex as usize]),
              vertex: first_vertex + vertex,
            });

            self.seams.add(place, SeamEdge::new(id, ends, cells));
          }
        }
      }

      self
        .mesh
        .corners
        .extend(polygon.corners.iter().map(|corner| first_vertex + corner));
      self.mesh.height_vertices.extend(polygon.height_vertices);
      self.mesh.height_triangles.extend(polygon.height_triangles);
      self.mesh.polygon_starts.push(PolygonStarts {
        corner: self.mesh.corners.len() as u32,
        height_vertex: self.mesh.height_vertices.len() as u32,
        height_triangle: self.mesh.height_triangles.len() as u32,
        ..PolygonStarts::default()
      });
    }

    self.mesh.tile_starts.push(self.mesh.get_polygon_count() as u32);
  }

  /// Returns the links no plain step crosses, with the polygon each starts on.
  fn get_links(&self) -> XrfResult<PolygonEntries<NavigationLink>> {
    let mut links: PolygonEntries<NavigationLink> = PolygonEntries::new();

    for (index, cell) in (0..).zip(self.heightfield.get_cells()) {
      for direction in 0..WalkableCell::DIRECTIONS.len() {
        let Some(to) = self.heightfield.get_link(index, direction) else {
          continue;
        };
        let Some(kind) = self.heightfield.get_link_kind(index, to, direction) else {
          continue;
        };
        let start: Vec3 = self.heightfield.get_middle(cell);
        let end: Vec3 = self.heightfield.get_middle(&self.heightfield.get_cells()[to as usize]);
        let link: NavigationLink = NavigationLink {
          kind,
          polygon: self.find_polygon(end)?,
          start,
          end,
        };

        links.add(self.find_polygon(start)?, link);
      }
    }

    Ok(links)
  }

  /// Finds the polygon a cell's middle stands on, or the nearest within a cell of one its outline left out.
  fn find_polygon(&self, middle: Vec3) -> XrfResult<NavigationPolygonId> {
    self
      .mesh
      .find_nearest_polygon(middle, self.heightfield.get_cell_size(), NavigationLinkKind::MAX_STEP)
      .ok_or_else(|| XrfError::invalid(format!("No ground lies under the end of a navigation link at {middle}")))
  }
}
