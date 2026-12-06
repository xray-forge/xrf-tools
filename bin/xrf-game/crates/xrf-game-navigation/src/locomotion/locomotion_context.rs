use xrf_game_objects::ObjectRegistry;

use crate::navigation::navigation_grid::NavigationGrid;

/// Per-step locomotion context: the object registry, whose places it moves, and the level's navigation grid, whose
/// ground it stands them on; `None` for a level without one, where heights follow the targets'.
pub struct LocomotionContext<'a> {
  pub objects: &'a mut ObjectRegistry,
  pub navigation_grid: Option<&'a NavigationGrid>,
}
