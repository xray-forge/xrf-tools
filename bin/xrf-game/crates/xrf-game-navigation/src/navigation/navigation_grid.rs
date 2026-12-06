use xrf_error::{XrfError, XrfResult};
use xrf_level::{LevelAiGrid, LevelAiHeader, LevelAiNode, LevelAiNodes};
use xrf_math::glam::Vec3;
use xrf_math::{EPS_S, Vector3d};

use crate::navigation::navigation_location::NavigationLocation;

/// A level's walkable cells, each a node with a ground plane and four neighbours (A* Pathfinding Project `GridGraph`).
/// xray16: `CLevelGraph`, the AI map of `level.ai`, whose nodes are level vertices.
///
/// The nodes stay packed as the file keeps them, sorted by cell, so a point's node is found by binary search. Lookups
/// use integer and basic float operations and `sqrt` alone, so they repeat on every platform, and allocate nothing.
#[derive(Clone, Debug, PartialEq)]
pub struct NavigationGrid {
  header: LevelAiHeader,
  grid: LevelAiGrid,
  nodes: LevelAiNodes,
}

impl NavigationGrid {
  /// Creates the grid of a map's header and nodes.
  ///
  /// # Errors
  ///
  /// Returns an error where the header's box and cell size span no grid or its count is not the nodes held.
  pub fn new(header: LevelAiHeader, nodes: LevelAiNodes) -> XrfResult<Self> {
    let grid: LevelAiGrid = header.get_grid()?;

    if nodes.get_count() != header.count as usize {
      return Err(XrfError::new_invalid_error(format!(
        "Level AI map header counts {} nodes but holds {}",
        header.count,
        nodes.get_count()
      )));
    }

    Ok(Self { header, grid, nodes })
  }

  /// Nodes the grid holds.
  pub fn get_node_count(&self) -> usize {
    self.nodes.get_count()
  }

  /// Bytes the packed nodes take.
  pub fn get_size(&self) -> usize {
    self.nodes.get_count() * self.nodes.get_version().get_node_size() as usize
  }

  /// The ground under `position`: the node covering its cell, by [`Self::find_node`], and its plane's height there;
  /// `None` off the grid or over a cell with no node (Unreal `ProjectPointToNavigation`).
  pub fn project_point(&self, position: Vec3, hint: Option<u32>) -> Option<NavigationLocation> {
    let index: u32 = self.find_node(position, hint)?;
    let node: LevelAiNode = self.nodes.get_node(index as usize)?;

    Some(NavigationLocation {
      position: Vec3::new(
        position.x,
        self.get_plane_height(&node, position.x, position.z),
        position.z,
      ),
      level_vertex: index,
    })
  }

  /// The node covering `position`'s cell; `None` off the grid or for an empty cell. xray16: `CLevelGraph::vertex`.
  ///
  /// `hint`, a node the point stood on, is taken while the point stays in its cell, then whichever of its four
  /// neighbours holds the cell, keeping a walker on the floor it walks. Otherwise the cell's nodes are found by binary
  /// search and, where floors stack, the highest whose plane is at or under the point wins, else the lowest over it
  /// (xray16: `CLevelGraph::vertex_id`).
  pub fn find_node(&self, position: Vec3, hint: Option<u32>) -> Option<u32> {
    let cell: u32 = self.find_cell(position.x, position.z)?;

    if let Some(index) = hint
      && let Some(node) = self.nodes.get_node(index as usize)
    {
      if node.packed_xz == cell {
        return Some(index);
      }

      let count: u32 = self.header.count;

      if let Some(neighbour) = node
        .get_neighbours(count)
        .find(|neighbour| self.get_cell(*neighbour) == Some(cell))
      {
        return Some(neighbour);
      }
    }

    self.search_node(cell, position)
  }

  /// The height of node `index`'s plane at `x`, `z`; `None` past the nodes. xray16: `CLevelGraph::vertex_plane_y`.
  pub fn get_height(&self, index: u32, x: f32, z: f32) -> Option<f32> {
    self
      .nodes
      .get_node(index as usize)
      .map(|node| self.get_plane_height(&node, x, z))
  }

  /// The cell's nodes by binary search over the sorted cells, the stacked floors chosen by `position`'s height.
  fn search_node(&self, cell: u32, position: Vec3) -> Option<u32> {
    let count: usize = self.nodes.get_count();
    let (mut low, mut high): (usize, usize) = (0, count);

    while low < high {
      let middle: usize = low + (high - low) / 2;

      if self.get_cell(middle as u32)? < cell {
        low = middle + 1;
      } else {
        high = middle;
      }
    }

    let first: LevelAiNode = self.nodes.get_node(low)?;

    if first.packed_xz != cell {
      return None;
    }

    let mut best: usize = low;
    let mut best_y: f32 = self.get_plane_height(&first, position.x, position.z);

    for index in low + 1..count {
      let node: LevelAiNode = self.nodes.get_node(index)?;

      if node.packed_xz != cell {
        break;
      }

      let y: f32 = self.get_plane_height(&node, position.x, position.z);
      let is_nearer: bool = if best_y <= position.y {
        y <= position.y && position.y - y < position.y - best_y
      } else {
        y <= position.y || y - position.y < best_y - position.y
      };

      if is_nearer {
        best = index;
        best_y = y;
      }
    }

    u32::try_from(best).ok()
  }

  /// The packed cell `x`, `z` falls in by the game's rule ([`LevelAiGrid::find_cell`]); `None` off the grid.
  fn find_cell(&self, x: f32, z: f32) -> Option<u32> {
    let (column, row): (i64, i64) = self.grid.find_cell(x, z);
    let rows: i64 = i64::from(self.grid.get_row_length());

    if !(0..i64::from(self.grid.get_column_length())).contains(&column) || !(0..rows).contains(&row) {
      return None;
    }

    u32::try_from(column * rows + row).ok()
  }

  /// Node `index`'s packed cell; `None` past the nodes.
  fn get_cell(&self, index: u32) -> Option<u32> {
    self.nodes.get_node(index as usize).map(|node| node.packed_xz)
  }

  /// The height at `x`, `z` of the plane through `node`'s position with its normal; the node's own height for a plane
  /// standing on edge, which no ray down meets.
  fn get_plane_height(&self, node: &LevelAiNode, x: f32, z: f32) -> f32 {
    let centre: Vector3d<f32> = self.header.get_node_position(node);
    let normal: Vector3d<f32> = node.get_normal();

    if normal.y.abs() < EPS_S {
      return centre.y;
    }

    centre.y - (normal.x * (x - centre.x) + normal.z * (z - centre.z)) / normal.y
  }
}
