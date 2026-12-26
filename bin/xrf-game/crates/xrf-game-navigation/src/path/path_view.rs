use xrf_game_objects::ObjectPlace;

use crate::navigation::navigation_grid::NavigationGrid;
use crate::navigation::navigation_location::NavigationLocation;

/// Level grid, place and tick with which a creature's path is planned and followed.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PathView<'a> {
  pub(crate) grid: &'a NavigationGrid,
  pub(crate) place: &'a ObjectPlace,
  pub(crate) tick: u64,
}

impl PathView<'_> {
  /// Returns the ground the creature stands on, or `None` off the map.
  pub(crate) fn locate(&self) -> Option<NavigationLocation> {
    self.grid.find_standing(self.place.position, self.place.level_vertex)
  }
}
