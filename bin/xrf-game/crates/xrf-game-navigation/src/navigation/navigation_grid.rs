use std::cmp::Ordering;

use xrf_error::{XrfError, XrfResult};
use xrf_level::{LevelAiGrid, LevelAiHeader, LevelAiNode, LevelAiNodes};
use xrf_math::glam::Vec3;
use xrf_math::{EPS_S, Vector3d};

use crate::navigation::navigation_cell::NavigationCell;
use crate::navigation::navigation_location::NavigationLocation;
use crate::navigation::navigation_raycast::NavigationRaycast;
use crate::region::region_graph::RegionGraph;

/// A level's walkable cells, each a node with a ground plane and four neighbours (A* Pathfinding Project `GridGraph`).
/// xray16: `CLevelGraph`, the AI map of `level.ai`, whose nodes are level vertices.
///
/// The nodes stay packed as the file keeps them, sorted by cell, so a point's node is found by binary search. Lookups
/// use integer and basic float operations and `sqrt` alone, so they repeat on every platform, and allocate nothing.
/// Beside them it holds the regions paths are searched over, built from the nodes and never saved.
#[derive(Clone, Debug, PartialEq)]
pub struct NavigationGrid {
  header: LevelAiHeader,
  grid: LevelAiGrid,
  nodes: LevelAiNodes,
  regions: RegionGraph,
}

impl NavigationGrid {
  /// How far inside its cell a blocked walk ends and a goal beside its cell is reached, in cells: past what rounding
  /// moves a point kilometres from the origin, so the point is found in that cell again.
  const EDGE_MARGIN: f32 = 0.01;

  /// Cells round a point off the grid within which the nearest node is looked for, 11 m on a shipped map.
  const NEAREST_CELLS: i64 = 16;

  /// Most metres the links of shipped maps climb and drop: a creature further under or over the ground than one step of
  /// a walk takes it is off the map.
  const MOST_CLIMB: f32 = 1.5;
  const MOST_DROP: f32 = 4.0;

  /// Creates the grid of a map's header and nodes, and groups the nodes into regions.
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

    let regions: RegionGraph = RegionGraph::new(&grid, &nodes);

    Ok(Self {
      header,
      grid,
      nodes,
      regions,
    })
  }

  /// Nodes the grid holds.
  pub fn get_node_count(&self) -> usize {
    self.nodes.get_count()
  }

  /// Regions the nodes are grouped into for searching long paths.
  pub fn get_region_count(&self) -> usize {
    self.regions.get_count()
  }

  /// Bytes the packed nodes and the regions take.
  pub fn get_size(&self) -> usize {
    self.nodes.get_count() * self.nodes.get_version().get_node_size() as usize + self.regions.get_size()
  }

  /// The middle of node `index`'s cell, on its plane; `None` past the nodes. xray16: `CLevelGraph::vertex_position`.
  pub fn get_node_location(&self, index: u32) -> Option<NavigationLocation> {
    let node: LevelAiNode = self.nodes.get_node(index as usize)?;
    let centre: Vector3d<f32> = self.header.get_node_position(&node);

    Some(NavigationLocation {
      position: Vec3::new(centre.x, centre.y, centre.z),
      level_vertex: index,
    })
  }

  /// The point of node `index`'s cell nearest `position` in the level's plane, on its plane: `position` itself where
  /// the cell holds it; `None` past the nodes.
  pub fn find_nearest_on_node(&self, index: u32, position: Vec3) -> Option<NavigationLocation> {
    let node: LevelAiNode = self.nodes.get_node(index as usize)?;

    Some(self.stand_on(index, &node, self.clamp_to_cell(&node, position)))
  }

  /// The ground at feet at `position`: the node covering their cell, by [`Self::find_node`], and its plane's height
  /// there; `None` off the grid or over a cell with no node (Unreal `ProjectPointToNavigation`). A floor no further
  /// over the feet than links climb comes before one below, as the map and the level's faces differ by centimetres and
  /// floors stack a body's height apart.
  pub fn project_point(&self, position: Vec3, hint: Option<u32>) -> Option<NavigationLocation> {
    let index: u32 = self.find_node(position + Vec3::Y * Self::MOST_CLIMB, hint)?;
    let node: LevelAiNode = self.nodes.get_node(index as usize)?;

    Some(self.stand_on(index, &node, position))
  }

  /// The ground a creature with its feet at `position` stands on, as [`Self::project_point`] finds it; `None` where it
  /// is further over or under the feet than links lead, as on a roof the map does not cover.
  pub fn find_standing(&self, position: Vec3, hint: Option<u32>) -> Option<NavigationLocation> {
    self
      .project_point(position, hint)
      .filter(|ground| Self::is_within_step(position, ground.position))
  }

  /// The ground a creature that landed with its feet at `position` walks on from: under it, or beside it within a cell
  /// where its own has no node, as against a wall, the floor chosen as [`Self::project_point`] does; `None` where there
  /// is none within the heights links lead over.
  pub fn find_landing(&self, position: Vec3) -> Option<NavigationLocation> {
    self
      .find_nearest(position + Vec3::Y * Self::MOST_CLIMB)
      .filter(|ground| {
        Self::is_within_step(position, ground.position)
          && (ground.position - position).with_y(0.0).length() <= self.get_cell_size()
      })
  }

  /// The middles of the cells within `reach` metres beside `position` whose floor lies no more under it than links drop
  /// and none over it, the nearest first, the first by column and row of equals.
  pub fn find_below(&self, position: Vec3, reach: f32) -> Vec<NavigationLocation> {
    let (column, row): (i64, i64) = self.grid.find_cell(position.x, position.z);
    let cells: i64 = (reach / self.get_cell_size()).ceil() as i64;
    let mut found: Vec<(f32, NavigationLocation)> = (-cells..=cells)
      .flat_map(|beside| (-cells..=cells).map(move |along| (column + beside, row + along)))
      .filter_map(|(column, row)| {
        let index: u32 = self.search_node(self.grid.pack_cell(column, row)?, position)?;
        let location: NavigationLocation = self.get_node_location(index)?;
        let distance: f32 = (location.position - position).with_y(0.0).length();

        (distance <= reach && (0.0..=Self::MOST_DROP).contains(&(position.y - location.position.y)))
          .then_some((distance, location))
      })
      .collect();

    found.sort_by(|(distance, _), (other, _)| distance.total_cmp(other));
    found.into_iter().map(|(_, location)| location).collect()
  }

  /// Whether links lead from feet at `position` to `ground` by their height.
  fn is_within_step(position: Vec3, ground: Vec3) -> bool {
    (-Self::MOST_DROP..=Self::MOST_CLIMB).contains(&(ground.y - position.y))
  }

  /// The node covering `position`'s cell; `None` off the grid or for an empty cell. xray16: `CLevelGraph::vertex`.
  ///
  /// `hint`, a node the point stood on, is taken while the point stays in its cell, then whichever of its four
  /// neighbours holds the cell, keeping a walker on the floor it walks. Otherwise the cell's nodes are found by binary
  /// search and, where floors stack, the highest whose plane is at or under the point wins, else the lowest over it
  /// (xray16: `CLevelGraph::vertex_id`).
  pub(crate) fn find_node(&self, position: Vec3, hint: Option<u32>) -> Option<u32> {
    let cell: u32 = self.find_cell(position.x, position.z)?;

    if let Some(index) = hint
      && let Some(hinted) = self.get_packed_cell(index)
    {
      if hinted == cell {
        return Some(index);
      }

      if let Some(neighbour) = self.find_linked(index, cell) {
        return Some(neighbour);
      }
    }

    self.search_node(cell, position)
  }

  /// The ground nearest `position` in the level's plane, within [`Self::NEAREST_CELLS`] of it: under it where a node is
  /// there, else at the edge of the nearest cell with one, the first by column and row of equals. xray16:
  /// `CLevelGraph::vertex`, which looks through every node.
  pub fn find_nearest(&self, position: Vec3) -> Option<NavigationLocation> {
    let (column, row): (i64, i64) = self.grid.find_cell(position.x, position.z);
    let mut nearest: Option<(NavigationLocation, f32)> = None;

    for ring in 0..=Self::NEAREST_CELLS {
      for beside in -ring..=ring {
        // The whole of the ring's first and last columns, and the two ends of those between.
        let step: usize = if beside.abs() == ring {
          1
        } else {
          (2 * ring).max(1) as usize
        };

        for along in (-ring..=ring).step_by(step) {
          let location: Option<NavigationLocation> = self
            .grid
            .pack_cell(column + beside, row + along)
            .and_then(|cell| self.search_node(cell, position))
            .and_then(|index| self.find_nearest_on_node(index, position));

          if let Some(location) = location {
            let distance: f32 = (location.position - position).with_y(0.0).length_squared();

            if nearest.is_none_or(|(_, least)| distance < least) {
              nearest = Some((location, distance));
            }
          }
        }
      }

      // A cell further out by a ring lies further by at least a cell's side.
      let reached: f32 = ring as f32 * self.grid.get_cell_size();

      if nearest.is_some_and(|(_, least)| least <= reached * reached) {
        break;
      }
    }

    nearest.map(|(location, _)| location)
  }

  /// Walks straight from `from`, on the node under it by [`Self::find_node`], toward `to` in the level's plane, from
  /// cell to linked cell; `None` when no node is under `from` (Detour `dtNavMeshQuery::raycast`). xray16:
  /// `CLevelGraph::check_position_in_direction`.
  ///
  /// A link is crossed whatever its height, as the map links only what can be walked. A corner is crossed where the
  /// links lead both ways round it to one node, so no walk cuts past a missing cell. The cells crossed are counted in
  /// whole numbers and the edges measured from `from`, so the walk ends in the very cell `to` is looked up in.
  pub fn raycast(&self, from: Vec3, hint: Option<u32>, to: Vec3) -> Option<NavigationRaycast> {
    self.walk(from, hint, to, |_| {})
  }

  /// Walks as [`Self::raycast`], handing each node it enters to `enter`.
  pub(crate) fn walk(
    &self,
    from: Vec3,
    hint: Option<u32>,
    to: Vec3,
    mut enter: impl FnMut(u32),
  ) -> Option<NavigationRaycast> {
    let mut index: u32 = self.find_node(from, hint)?;
    let (mut column, mut row): (i64, i64) = self.grid.unpack_cell(self.get_packed_cell(index)?);
    let travel: Vec3 = to - from;
    let goal: (i64, i64) = self.grid.find_cell(to.x, to.z);

    loop {
      let (centre_x, centre_z): (f32, f32) = self.grid.get_cell_position(column, row);
      let (step_x, step_z): (i64, i64) = ((goal.0 - column).signum(), (goal.1 - row).signum());

      if step_x == 0 && step_z == 0 {
        return Some(NavigationRaycast {
          location: self.stand_on(index, &self.nodes.get_node(index as usize)?, to),
          is_blocked: false,
        });
      }

      let half: f32 = self.grid.get_cell_size() / 2.0;
      // The share of the way at which the next edge along each axis lies.
      let edge_x: f32 = Self::find_edge(centre_x + half * step_x as f32 - from.x, travel.x, step_x);
      let edge_z: f32 = Self::find_edge(centre_z + half * step_z as f32 - from.z, travel.z, step_z);
      let step: (i64, i64) = match edge_x.partial_cmp(&edge_z) {
        Some(Ordering::Less) => (step_x, 0),
        Some(Ordering::Greater) => (0, step_z),
        _ => (step_x, step_z),
      };
      let next: Option<u32> = if step.0 != 0 && step.1 != 0 {
        self.find_past_corner(index, (column, row), step)
      } else {
        self.find_linked_at(index, column + step.0, row + step.1)
      };

      if let Some(next) = next {
        enter(next);
        index = next;
        column += step.0;
        row += step.1;
      } else {
        let node: LevelAiNode = self.nodes.get_node(index as usize)?;
        let stop: Vec3 = self.clamp_to_cell(&node, from + travel * edge_x.min(edge_z));

        return Some(NavigationRaycast {
          location: self.stand_on(index, &node, stop),
          is_blocked: true,
        });
      }
    }
  }

  /// Whether a straight walk from `from` gets to `to`, both on the grid, and on its floor.
  pub(crate) fn is_way_clear(&self, from: NavigationLocation, to: NavigationLocation) -> bool {
    self
      .raycast(from.position, Some(from.level_vertex), to.position)
      .is_some_and(|walk| !walk.is_blocked && walk.location.level_vertex == to.level_vertex)
  }

  /// Size in metres of a cell along each axis.
  pub(crate) fn get_cell_size(&self) -> f32 {
    self.grid.get_cell_size()
  }

  /// Whether any walk leads from node `from` to node `to`, searching none.
  pub(crate) fn is_reachable(&self, from: u32, to: u32) -> bool {
    self
      .regions
      .find_region(from)
      .zip(self.regions.find_region(to))
      .is_some_and(|(from, to)| self.regions.is_reachable(from, to))
  }

  /// The regions the nodes are grouped into.
  pub(crate) fn get_regions(&self) -> &RegionGraph {
    &self.regions
  }

  /// Node `index`'s cell; `None` past the nodes.
  pub(crate) fn get_cell(&self, index: u32) -> Option<NavigationCell> {
    self
      .get_packed_cell(index)
      .map(|packed| NavigationCell::unpack(&self.grid, packed))
  }

  /// The nodes node `index` links to across its four edges, in the order round the cell; none past the nodes.
  pub(crate) fn get_links(&self, index: u32) -> [Option<u32>; 4] {
    self.nodes.get_links(index as usize).map_or([None; 4], |links| {
      links.map(|link| (link < self.header.count).then_some(link))
    })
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

      if self.get_packed_cell(middle as u32)? < cell {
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

  /// `position` brought into `node`'s cell, a margin within its edges.
  fn clamp_to_cell(&self, node: &LevelAiNode, position: Vec3) -> Vec3 {
    let (x, z): (f32, f32) = self.grid.unpack(node.packed_xz);
    let reach: f32 = self.grid.get_cell_size() * (0.5 - Self::EDGE_MARGIN);

    Vec3::new(
      position.x.max(x - reach).min(x + reach),
      position.y,
      position.z.max(z - reach).min(z + reach),
    )
  }

  /// The share of a walk covering `travel` along one axis at which it meets an edge `offset` off its start; never met
  /// when no `step` is left along the axis.
  fn find_edge(offset: f32, travel: f32, step: i64) -> f32 {
    if step == 0 { f32::INFINITY } else { offset / travel }
  }

  /// The node past the corner of node `index`'s `cell` that `step` leads over, where the links lead to it both ways
  /// round.
  fn find_past_corner(&self, index: u32, cell: (i64, i64), step: (i64, i64)) -> Option<u32> {
    let past: (i64, i64) = (cell.0 + step.0, cell.1 + step.1);
    let through = |column: i64, row: i64| -> Option<u32> {
      let beside: u32 = self.find_linked_at(index, column, row)?;

      self.find_linked_at(beside, past.0, past.1)
    };

    through(past.0, cell.1).filter(|index| through(cell.0, past.1) == Some(*index))
  }

  /// The node that node `index` links to in the cell at `column`, `row`.
  fn find_linked_at(&self, index: u32, column: i64, row: i64) -> Option<u32> {
    self.find_linked(index, self.grid.pack_cell(column, row)?)
  }

  /// The node that node `index` links to in packed `cell`.
  fn find_linked(&self, index: u32, cell: u32) -> Option<u32> {
    self
      .get_links(index)
      .into_iter()
      .flatten()
      .find(|neighbour| self.get_packed_cell(*neighbour) == Some(cell))
  }

  /// The packed cell `x`, `z` falls in by the game's rule ([`LevelAiGrid::find_cell`]); `None` off the grid.
  fn find_cell(&self, x: f32, z: f32) -> Option<u32> {
    let (column, row): (i64, i64) = self.grid.find_cell(x, z);

    self.grid.pack_cell(column, row)
  }

  /// Node `index`'s packed cell; `None` past the nodes.
  fn get_packed_cell(&self, index: u32) -> Option<u32> {
    self.nodes.get_packed_xz(index as usize)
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
