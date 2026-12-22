use xrf_collections::HashSet;

use crate::navigation::navigation_cell::NavigationCell;
use crate::navigation::navigation_grid::NavigationGrid;
use crate::navigation::navigation_location::NavigationLocation;

/// What crossing `grid` costs one creature (Detour `dtQueryFilter`, Unreal `FNavigationQueryFilter`): every node a
/// search looks at is asked of this value alone. A creature goes some way round to pass nobody standing still, and one
/// wider than a cell to keep off walls. Nothing is closed to anybody, so where a way leads is the level's alone to say.
#[derive(Clone, Copy, Debug)]
pub(crate) struct NavigationFilter<'a> {
  pub(crate) grid: &'a NavigationGrid,
  /// The nodes that bodies stand still on.
  pub(crate) occupied: &'a HashSet<u32>,
  /// Radius in metres of the creature's body.
  pub(crate) radius: f32,
}

impl NavigationFilter<'_> {
  /// What a node somebody stands on costs beside the step into it: a way ten cells longer.
  const OCCUPIED_COST: u32 = 10 * NavigationCell::STRAIGHT_COST;

  /// What a node beside a wall costs a body reaching past its cell: a way two cells longer.
  const WALL_COST: u32 = 2 * NavigationCell::STRAIGHT_COST;

  /// Returns what node `index` costs the creature beside the step into it.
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

  /// Returns what the nodes that a straight walk from `from` to `to` enters cost beside its length; `None` where it
  /// does not get there (Detour `DT_RAYCAST_USE_COSTS`).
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
