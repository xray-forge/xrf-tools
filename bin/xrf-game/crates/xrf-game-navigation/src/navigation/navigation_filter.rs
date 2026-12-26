use xrf_collections::HashSet;

use crate::navigation::navigation_cell::NavigationCell;
use crate::navigation::navigation_grid::NavigationGrid;
use crate::navigation::navigation_location::NavigationLocation;

/// Cost of crossing `grid` for one creature (Detour `dtQueryFilter`, Unreal `FNavigationQueryFilter`), the only source
/// of node costs in a search.
///
/// A creature goes some way round bodies that stand still, and one wider than a cell keeps off walls. No node is closed
/// to anybody.
#[derive(Clone, Copy, Debug)]
pub(crate) struct NavigationFilter<'a> {
  pub(crate) grid: &'a NavigationGrid,
  /// Nodes under still bodies.
  pub(crate) occupied: &'a HashSet<u32>,
  /// Radius in metres of the creature's body.
  pub(crate) radius: f32,
}

impl NavigationFilter<'_> {
  /// Extra cost of a node somebody stands on: a way ten cells longer.
  const OCCUPIED_COST: u32 = 10 * NavigationCell::STRAIGHT_COST;

  /// Extra cost of a node beside a wall for a body wider than its cell: a way two cells longer.
  const WALL_COST: u32 = 2 * NavigationCell::STRAIGHT_COST;

  /// Returns the cost of node `index` for the creature besides the step into it.
  pub(crate) fn get_extra_cost(self, index: u32) -> u32 {
    let occupied: u32 = if self.occupied.contains(&index) {
      Self::OCCUPIED_COST
    } else {
      0
    };
    let is_beside_wall: bool =
      self.radius > self.grid.get_cell_size() / 2.0 && self.grid.get_links(index).contains(&None);

    if is_beside_wall {
      occupied + Self::WALL_COST
    } else {
      occupied
    }
  }

  /// Returns the extra cost of the nodes a straight walk from `from` to `to` enters, or `None` when it does not get
  /// there (Detour `DT_RAYCAST_USE_COSTS`).
  pub(crate) fn measure_walk(self, from: NavigationLocation, to: NavigationLocation) -> Option<u32> {
    let mut cost: u32 = 0;

    self
      .grid
      .walk(from.position, Some(from.level_vertex), to.position, |index| {
        cost += self.get_extra_cost(index);
      })
      .is_some_and(|walk| !walk.is_blocked && walk.location.level_vertex == to.level_vertex)
      .then_some(cost)
  }
}
