use std::cmp::Ordering;

use xray_level::{LevelAiGrid, LevelAiHeader, LevelAiNode, LevelAiNodes};
use xrf_error::{XrfError, XrfResult};
use xrf_math::glam::Vec3;
use xrf_math::{EPS_S, Vector3d};

use crate::navigation::navigation_cell::NavigationCell;
use crate::navigation::navigation_location::NavigationLocation;
use crate::navigation::navigation_raycast::NavigationRaycast;
use crate::region::region_graph::RegionGraph;

/// Walkable cells of a level, each a node with a ground plane and four neighbours: the AI map of `level.ai`, X-Ray's
/// `CLevelGraph`.
///
/// The nodes stay packed and sorted by cell as in the file, so a point's node is found by binary search. Lookups
/// allocate nothing, and use only integer and basic float operations and `sqrt`, so they repeat on every platform.
///
/// The grid also holds the regions paths are searched over, built from the nodes and never saved.
#[derive(Clone, Debug, PartialEq)]
pub struct NavigationGrid {
  header: LevelAiHeader,
  grid: LevelAiGrid,
  nodes: LevelAiNodes,
  regions: RegionGraph,
}

impl NavigationGrid {
  /// Distance from a cell's edge, in cells, at which a blocked walk ends and a goal beside the cell is reached.
  ///
  /// It is more than rounding moves a point kilometres from the origin, so the point is found in that cell again.
  const EDGE_MARGIN: f32 = 0.01;

  /// Cells around a point off the grid within which the nearest node is searched, 11 m on a shipped map.
  const NEAREST_CELLS: i64 = 16;

  /// Most metres a link of a shipped map climbs. A creature further than that under the ground is off the map.
  const MOST_CLIMB: f32 = 1.5;
  /// Most metres a link of a shipped map drops. A creature further than that over the ground is off the map.
  const MOST_DROP: f32 = 4.0;

  /// Creates the grid of a map's header and nodes, and groups the nodes into regions.
  ///
  /// # Errors
  ///
  /// Returns an error when the header's box and cell size span no grid, or its count differs from the nodes held.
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

  /// Returns the number of nodes.
  pub fn get_node_count(&self) -> usize {
    self.nodes.get_count()
  }

  /// Returns the number of regions, over which long paths are searched.
  pub fn get_region_count(&self) -> usize {
    self.regions.get_count()
  }

  /// Returns the size in bytes of the packed nodes and the regions.
  pub fn get_size(&self) -> usize {
    self.nodes.get_count() * self.nodes.get_version().get_node_size() as usize + self.regions.get_size()
  }

  /// Returns the middle of node `index`'s cell on its plane, or `None` past the nodes (`CLevelGraph::vertex_position`).
  pub fn get_node_location(&self, index: u32) -> Option<NavigationLocation> {
    let node: LevelAiNode = self.nodes.get_node(index as usize)?;
    let centre: Vector3d<f32> = self.header.get_node_position(&node);

    Some(NavigationLocation {
      position: Vec3::new(centre.x, centre.y, centre.z),
      level_vertex: index,
    })
  }

  /// Returns the point of node `index`'s cell nearest `position` in the level's plane, on the node's plane, or `None`
  /// past the nodes.
  pub fn find_nearest_on_node(&self, index: u32, position: Vec3) -> Option<NavigationLocation> {
    let node: LevelAiNode = self.nodes.get_node(index as usize)?;

    Some(self.stand_on(index, &node, self.clamp_to_cell(&node, position)))
  }

  /// Returns the ground at feet at `position`, or `None` off the grid or over a cell with no node (Unreal
  /// `ProjectPointToNavigation`).
  ///
  /// `hint` is a node the feet stood on. Of stacked floors, the highest no further over the feet than links climb wins,
  /// as the map and the level's faces differ by centimetres.
  pub fn project_point(&self, position: Vec3, hint: Option<u32>) -> Option<NavigationLocation> {
    let index: u32 = self.find_node(position + Vec3::Y * Self::MOST_CLIMB, hint)?;
    let node: LevelAiNode = self.nodes.get_node(index as usize)?;

    Some(self.stand_on(index, &node, position))
  }

  /// Returns the ground a creature with its feet at `position` stands on, as [`Self::project_point`] finds it.
  ///
  /// Returns `None` when the ground is further over or under the feet than links lead, as on a roof the map does not
  /// cover.
  pub fn find_standing(&self, position: Vec3, hint: Option<u32>) -> Option<NavigationLocation> {
    self
      .project_point(position, hint)
      .filter(|ground| Self::is_within_step(position, ground.position))
  }

  /// Returns the ground a creature that landed with its feet at `position` walks on from, or `None` without one within
  /// the heights links lead over.
  ///
  /// The ground may lie beside the feet by up to a cell when their own cell has no node, as against a wall. Stacked
  /// floors are chosen as in [`Self::project_point`].
  pub fn find_landing(&self, position: Vec3) -> Option<NavigationLocation> {
    self.find_nearest(position).filter(|ground| {
      Self::is_within_step(position, ground.position)
        && (ground.position - position).with_y(0.0).length() <= self.get_cell_size()
    })
  }

  /// Returns the middles of the cells within `reach` metres beside `position` whose floor is level with it or under it
  /// by no more than links drop.
  ///
  /// They are ordered by distance, then by column and row.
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

  /// Returns whether links lead over the height from feet at `position` to `ground`.
  fn is_within_step(position: Vec3, ground: Vec3) -> bool {
    (-Self::MOST_DROP..=Self::MOST_CLIMB).contains(&(ground.y - position.y))
  }

  /// Returns the node covering `position`'s cell, or `None` off the grid or for an empty cell (`CLevelGraph::vertex`).
  ///
  /// `hint`, a node the point stood on, is taken while the point stays in its cell, then whichever of its four
  /// neighbours holds the cell. That keeps a walker on its floor.
  ///
  /// Otherwise the cell's nodes are found by binary search. Of stacked floors, the highest at or under the point wins,
  /// else the lowest over it (`CLevelGraph::vertex_id`).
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

  /// Returns the ground nearest `position` in the level's plane, or `None` without any within `NEAREST_CELLS`
  /// (`CLevelGraph::vertex`).
  ///
  /// It is under the point when a node is there, else at the edge of the nearest cell with one. Of equals, the first by
  /// column and row wins. Stacked floors are chosen as in [`Self::project_point`].
  pub fn find_nearest(&self, position: Vec3) -> Option<NavigationLocation> {
    let position: Vec3 = position + Vec3::Y * Self::MOST_CLIMB;
    let (column, row): (i64, i64) = self.grid.find_cell(position.x, position.z);
    let mut nearest: Option<(NavigationLocation, f32)> = None;

    for ring in 0..=Self::NEAREST_CELLS {
      for beside in -ring..=ring {
        // The first and last columns of the ring are walked whole, those between only at their two ends.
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

      // A cell one ring further out lies at least a cell's side further away.
      let reached: f32 = ring as f32 * self.grid.get_cell_size();

      if nearest.is_some_and(|(_, least)| least <= reached * reached) {
        break;
      }
    }

    nearest.map(|(location, _)| location)
  }

  /// Walks straight from `from` toward `to` in the level's plane, from cell to linked cell (Detour
  /// `dtNavMeshQuery::raycast`, `CLevelGraph::check_position_in_direction`).
  ///
  /// Returns `None` when no node is under `from`, for which `hint` is a node it stood on. A link is crossed at any
  /// height, as the map links only walkable cells. A corner is crossed when the links lead both ways round it to one
  /// node, so no walk cuts past a missing cell.
  ///
  /// Cells are counted in whole numbers and edges measured from `from`, so the walk ends in the cell `to` is looked up
  /// in.
  pub fn raycast(&self, from: Vec3, hint: Option<u32>, to: Vec3) -> Option<NavigationRaycast> {
    self.walk(from, hint, to, |_| {})
  }

  /// Walks as [`Self::raycast`] does, calling `enter` with each node entered.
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
      // Share of the way at which the next edge along each axis lies.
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

  /// Returns whether a straight walk from `from` gets to `to` on its floor.
  pub(crate) fn is_way_clear(&self, from: NavigationLocation, to: NavigationLocation) -> bool {
    self
      .raycast(from.position, Some(from.level_vertex), to.position)
      .is_some_and(|walk| !walk.is_blocked && walk.location.level_vertex == to.level_vertex)
  }

  /// Returns the size in metres of a cell along each axis.
  pub(crate) fn get_cell_size(&self) -> f32 {
    self.grid.get_cell_size()
  }

  /// Returns whether any walk leads from node `from` to node `to`, without a path search.
  pub(crate) fn is_reachable(&self, from: u32, to: u32) -> bool {
    self
      .regions
      .find_region(from)
      .zip(self.regions.find_region(to))
      .is_some_and(|(from, to)| self.regions.is_reachable(from, to))
  }

  /// Returns the regions the nodes are grouped into.
  pub(crate) fn get_regions(&self) -> &RegionGraph {
    &self.regions
  }

  /// Returns the cell of node `index`, or `None` past the nodes.
  pub(crate) fn get_cell(&self, index: u32) -> Option<NavigationCell> {
    self
      .get_packed_cell(index)
      .map(|packed| NavigationCell::unpack(&self.grid, packed))
  }

  /// Returns the nodes that node `index` links to across its four edges, in order round the cell, all `None` past the
  /// nodes.
  pub(crate) fn get_links(&self, index: u32) -> [Option<u32>; 4] {
    self.nodes.get_links(index as usize).map_or([None; 4], |links| {
      links.map(|link| (link < self.header.count).then_some(link))
    })
  }

  /// Returns the height of node `index`'s plane at `x`, `z`, or `None` past the nodes (`CLevelGraph::vertex_plane_y`).
  pub fn get_height(&self, index: u32, x: f32, z: f32) -> Option<f32> {
    self
      .nodes
      .get_node(index as usize)
      .map(|node| self.get_plane_height(&node, x, z))
  }

  /// Returns the node of `cell` for the height of `position`, by binary search over the sorted cells.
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

  /// Returns `position` put on the plane of `node`, whose index is `index`.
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

  /// Returns `position` moved into `node`'s cell, a margin within its edges.
  fn clamp_to_cell(&self, node: &LevelAiNode, position: Vec3) -> Vec3 {
    let (x, z): (f32, f32) = self.grid.unpack(node.packed_xz);
    let reach: f32 = self.grid.get_cell_size() * (0.5 - Self::EDGE_MARGIN);

    Vec3::new(
      position.x.max(x - reach).min(x + reach),
      position.y,
      position.z.max(z - reach).min(z + reach),
    )
  }

  /// Returns the share of a walk covering `travel` along one axis at which it meets an edge `offset` from its start. It
  /// is infinite when no `step` is left.
  fn find_edge(offset: f32, travel: f32, step: i64) -> f32 {
    if step == 0 { f32::INFINITY } else { offset / travel }
  }

  /// Returns the node past the corner of node `index`'s `cell` in the direction of `step`, when the links lead to it
  /// both ways round.
  fn find_past_corner(&self, index: u32, cell: (i64, i64), step: (i64, i64)) -> Option<u32> {
    let past: (i64, i64) = (cell.0 + step.0, cell.1 + step.1);
    let through = |column: i64, row: i64| -> Option<u32> {
      let beside: u32 = self.find_linked_at(index, column, row)?;

      self.find_linked_at(beside, past.0, past.1)
    };

    through(past.0, cell.1).filter(|index| through(cell.0, past.1) == Some(*index))
  }

  /// Returns the node that node `index` links to in the cell at `column`, `row`.
  fn find_linked_at(&self, index: u32, column: i64, row: i64) -> Option<u32> {
    self.find_linked(index, self.grid.pack_cell(column, row)?)
  }

  /// Returns the node that node `index` links to in packed `cell`.
  fn find_linked(&self, index: u32, cell: u32) -> Option<u32> {
    self
      .get_links(index)
      .into_iter()
      .flatten()
      .find(|neighbour| self.get_packed_cell(*neighbour) == Some(cell))
  }

  /// Returns the packed cell that `x`, `z` falls in by [`LevelAiGrid::find_cell`], or `None` off the grid.
  fn find_cell(&self, x: f32, z: f32) -> Option<u32> {
    let (column, row): (i64, i64) = self.grid.find_cell(x, z);

    self.grid.pack_cell(column, row)
  }

  /// Returns the packed cell of node `index`, or `None` past the nodes.
  fn get_packed_cell(&self, index: u32) -> Option<u32> {
    self.nodes.get_packed_xz(index as usize)
  }

  /// Returns the height at `x`, `z` of the plane through `node`, or the node's own height for a vertical plane.
  fn get_plane_height(&self, node: &LevelAiNode, x: f32, z: f32) -> f32 {
    let centre: Vector3d<f32> = self.header.get_node_position(node);
    let normal: Vector3d<f32> = node.get_normal();

    if normal.y.abs() < EPS_S {
      return centre.y;
    }

    centre.y - (normal.x * (x - centre.x) + normal.z * (z - centre.z)) / normal.y
  }
}
