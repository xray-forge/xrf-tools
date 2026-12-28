use xrf_math::glam::{Vec2, Vec3};

use crate::mesh::navigation_link_kind::NavigationLinkKind;
use crate::mesh::navigation_mesh::NavigationMesh;
use crate::tile::tile_cells::TileCells;

/// Ends of a mesh's portals that are the corner of a wall, off which a body keeps, rather than open ground.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct PortalCorners {
  /// Whether the left and the right end of each portal is one.
  of_portals: Vec<[bool; 2]>,
}

impl PortalCorners {
  /// Finds the corners of `mesh`, whose polygons and portals are complete.
  pub(crate) fn find(mesh: &NavigationMesh) -> Self {
    // Every end is the corner of a cell, so its cell's place names it whichever tile it is of.
    let cell_size: f32 = mesh.tile_size / TileCells::TILE_SIDE as f32;
    let get_corner = |at: Vec3| -> [i32; 2] {
      ((Vec2::new(at.x, at.z) - mesh.corner) / cell_size)
        .round()
        .as_ivec2()
        .to_array()
    };
    let mut walls: Vec<WallEnd> = mesh
      .get_polygon_ids()
      .flat_map(|id| mesh.get_polygon(id).find_walls())
      .flatten()
      .map(|end| WallEnd {
        corner: get_corner(end),
        height: end.y,
      })
      .collect();

    walls.sort_unstable_by_key(|wall| wall.corner);

    let is_corner = |end: &Vec3| -> bool {
      let corner: [i32; 2] = get_corner(*end);
      let first: usize = walls.partition_point(|wall| wall.corner < corner);

      walls[first..]
        .iter()
        .take_while(|wall| wall.corner == corner)
        .any(|wall| (wall.height - end.y).abs() <= NavigationLinkKind::MAX_STEP)
    };
    // Asked once a vertex, as several portals end at each.
    let corners: Vec<bool> = mesh.vertices.iter().map(is_corner).collect();

    Self {
      of_portals: mesh
        .portals
        .iter()
        .map(|portal| [portal.left, portal.right].map(|vertex| corners[vertex as usize]))
        .collect(),
    }
  }

  /// Returns whether the left and the right end of portal `index` of the mesh is a wall's corner.
  pub(crate) fn get(&self, index: u32) -> [bool; 2] {
    self.of_portals[index as usize]
  }

  /// Returns the size of the list in bytes.
  pub(crate) fn get_size(&self) -> usize {
    size_of_val(self.of_portals.as_slice())
  }
}

/// End of a wall.
#[derive(Clone, Copy, Debug)]
struct WallEnd {
  /// Column and row of cells it lies between.
  corner: [i32; 2],
  height: f32,
}
