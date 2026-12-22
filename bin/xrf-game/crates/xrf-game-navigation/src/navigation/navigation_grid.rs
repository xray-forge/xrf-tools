use xrf_error::{XrfError, XrfResult};
use xrf_level::{LevelAiGrid, LevelAiHeader, LevelAiNode, LevelAiNodes};
use xrf_math::glam::Vec3;
use xrf_math::{EPS_S, Vector3d};

use crate::navigation::navigation_location::NavigationLocation;
use crate::navigation::navigation_raycast::NavigationRaycast;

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
  /// How far inside its cell a blocked walk ends, in cells: past what rounding moves a point kilometres from the
  /// origin, so the point is found in that cell again.
  const EDGE_MARGIN: f32 = 0.01;

  /// Creates the grid of a map's header and nodes.
  ///
  /// # Errors
  ///
  /// Returns an error where the header's box and cell size span no grid or its count is not the nodes held.
  pub fn new(header: LevelAiHeader, nodes: LevelAiNodes) -> XrfResult<Self> {
    let grid: LevelAiGrid = header.get_grid()?;

    if nodes.get_count() != header.count as usize {
      return Err(XrfError::invalid(format!(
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

    Some(self.stand_on(index, &node, position))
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

      if let Some(neighbour) = self.find_linked(&node, cell) {
        return Some(neighbour);
      }
    }

    self.search_node(cell, position)
  }

  /// Walks straight from `from`, on the node under it by [`Self::find_node`], toward `to` in the level's plane, from
  /// cell to linked cell; `None` when no node is under `from` (Detour `dtNavMeshQuery::raycast`). xray16:
  /// `CLevelGraph::check_position_in_direction`.
  ///
  /// A link is crossed whatever its height, as the map links only what can be walked. A corner is crossed where the
  /// links lead both ways round it to one node, so no walk cuts past a missing cell. The cells crossed are counted in
  /// whole numbers and the edges measured from `from`, so the walk ends in the very cell `to` is looked up in.
  pub fn raycast(&self, from: Vec3, hint: Option<u32>, to: Vec3) -> Option<NavigationRaycast> {
    let mut index: u32 = self.find_node(from, hint)?;
    let mut node: LevelAiNode = self.nodes.get_node(index as usize)?;
    let travel: Vec3 = to - from;
    let goal: (i64, i64) = self.grid.find_cell(to.x, to.z);

    loop {
      let (column, row): (i64, i64) = self.grid.unpack_cell(node.packed_xz);
      let (centre_x, centre_z): (f32, f32) = self.grid.get_cell_position(column, row);
      let (step_x, step_z): (i64, i64) = ((goal.0 - column).signum(), (goal.1 - row).signum());

      if step_x == 0 && step_z == 0 {
        return Some(NavigationRaycast {
          location: self.stand_on(index, &node, to),
          is_blocked: false,
        });
      }

      let half: f32 = self.grid.get_cell_size() / 2.0;
      // The share of the way at which the next edge along each axis lies.
      let edge_x: f32 = Self::find_edge(centre_x + half * step_x as f32 - from.x, travel.x, step_x);
      let edge_z: f32 = Self::find_edge(centre_z + half * step_z as f32 - from.z, travel.z, step_z);
      let next: Option<u32> = if edge_x < edge_z {
        self.find_linked_at(&node, column + step_x, row)
      } else if edge_z < edge_x {
        self.find_linked_at(&node, column, row + step_z)
      } else {
        self.find_past_corner(&node, (column, row), (step_x, step_z))
      };

      if let Some(next) = next {
        index = next;
        node = self.nodes.get_node(index as usize)?;
      } else {
        let reach: f32 = half - self.grid.get_cell_size() * Self::EDGE_MARGIN;
        let mut stop: Vec3 = from + travel * edge_x.min(edge_z);

        stop.x = stop.x.max(centre_x - reach).min(centre_x + reach);
        stop.z = stop.z.max(centre_z - reach).min(centre_z + reach);

        return Some(NavigationRaycast {
          location: self.stand_on(index, &node, stop),
          is_blocked: true,
        });
      }
    }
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

  /// `position` stood on the plane of `node`, the grid's node `index`.
  fn stand_on(&self, index: u32, node: &LevelAiNode, position: Vec3) -> NavigationLocation {
    NavigationLocation {
      position: Vec3::new(
        position.x,
        self.get_plane_height(node, position.x, position.z),
        position.z,
      ),
      level_vertex: index,
    }
  }

  /// The share of a walk covering `travel` along one axis at which it meets an edge `offset` off its start; never met
  /// when no `step` is left along the axis.
  fn find_edge(offset: f32, travel: f32, step: i64) -> f32 {
    if step == 0 { f32::INFINITY } else { offset / travel }
  }

  /// The node past the corner of `node`'s `cell` that `step` leads over, where the links lead to it both ways round.
  fn find_past_corner(&self, node: &LevelAiNode, cell: (i64, i64), step: (i64, i64)) -> Option<u32> {
    let past: (i64, i64) = (cell.0 + step.0, cell.1 + step.1);
    let through = |column: i64, row: i64| -> Option<u32> {
      let beside: u32 = self.find_linked_at(node, column, row)?;

      self.find_linked_at(&self.nodes.get_node(beside as usize)?, past.0, past.1)
    };

    through(past.0, cell.1).filter(|index| through(cell.0, past.1) == Some(*index))
  }

  /// The node `node` links to in the cell at `column`, `row`.
  fn find_linked_at(&self, node: &LevelAiNode, column: i64, row: i64) -> Option<u32> {
    self.find_linked(node, self.grid.pack_cell(column, row)?)
  }

  /// The node `node` links to in packed `cell`.
  fn find_linked(&self, node: &LevelAiNode, cell: u32) -> Option<u32> {
    node
      .get_neighbours(self.header.count)
      .find(|neighbour| self.get_cell(*neighbour) == Some(cell))
  }

  /// The packed cell `x`, `z` falls in by the game's rule ([`LevelAiGrid::find_cell`]); `None` off the grid.
  fn find_cell(&self, x: f32, z: f32) -> Option<u32> {
    let (column, row): (i64, i64) = self.grid.find_cell(x, z);

    self.grid.pack_cell(column, row)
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
