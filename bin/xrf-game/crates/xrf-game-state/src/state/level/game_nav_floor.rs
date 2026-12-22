use xrf_game_movement::{NavFloor, NavFloorLocation};
use xrf_game_navigation::{NavigationGrid, NavigationLocation};
use xrf_math::glam::Vec3;

/// The played level's AI map as movement walks it.
pub(crate) struct GameNavFloor<'a> {
  pub(crate) grid: &'a NavigationGrid,
}

impl NavFloor for GameNavFloor<'_> {
  fn walk(&self, from: Vec3, near: Option<u32>, to: Vec3) -> Option<NavFloorLocation> {
    let NavigationLocation { position, level_vertex } = self.grid.raycast(from, near, to)?.location;

    Some(NavFloorLocation { position, level_vertex })
  }
}
