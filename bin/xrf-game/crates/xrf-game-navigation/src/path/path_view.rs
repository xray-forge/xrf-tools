use xrf_game_objects::ObjectPlace;

use crate::navigation::navigation_grid::NavigationGrid;
use crate::navigation::navigation_location::NavigationLocation;

/// What a creature's path is planned and followed over: its level's grid, where it stands on it and when.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PathView<'a> {
  pub(crate) grid: &'a NavigationGrid,
  pub(crate) place: &'a ObjectPlace,
  pub(crate) tick: u64,
}

impl PathView<'_> {
  /// Returns the ground the creature stands on; `None` off the map.
  pub(crate) fn locate(&self) -> Option<NavigationLocation> {
    self.grid.find_standing(self.place.position, self.place.level_vertex)
  }
}
