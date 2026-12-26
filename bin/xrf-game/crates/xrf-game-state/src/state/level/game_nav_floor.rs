use xrf_game_movement::{NavFloor, NavFloorLocation};
use xrf_game_navigation::{NavigationGrid, NavigationLocation};
use xrf_math::glam::Vec3;

/// AI map of the played level as the ground for movement.
pub(crate) struct GameNavFloor<'a> {
  pub(crate) grid: &'a NavigationGrid,
}

impl NavFloor for GameNavFloor<'_> {
  fn walk(&self, from: Vec3, near: Option<u32>, to: Vec3) -> Option<NavFloorLocation> {
    self
      .grid
      .raycast(from, near, to)
      .map(|walk| Self::to_floor(walk.location))
  }

  fn find_standing(&self, feet: Vec3) -> Option<NavFloorLocation> {
    self.grid.find_standing(feet, None).map(Self::to_floor)
  }

  fn find_landing(&self, feet: Vec3) -> Option<NavFloorLocation> {
    self.grid.find_landing(feet).map(Self::to_floor)
  }

  fn find_below(&self, feet: Vec3, reach: f32) -> Vec<NavFloorLocation> {
    self
      .grid
      .find_below(feet, reach)
      .into_iter()
      .map(Self::to_floor)
      .collect()
  }
}

impl GameNavFloor<'_> {
  /// Converts a grid `location` to movement's type.
  fn to_floor(NavigationLocation { position, level_vertex }: NavigationLocation) -> NavFloorLocation {
    NavFloorLocation { position, level_vertex }
  }
}
