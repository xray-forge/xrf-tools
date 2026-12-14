use xrf_game_navigation::NavigationGrid;

/// A level's AI map as the game reads it: the navigation grid, `None` for a level without a map, and the level's
/// identity, the hash of the map's bytes (0 without one). The map is built from the level's geometry, so a level rebuilt
/// with other geometry has another identity, which a save names its level by.
#[derive(Debug)]
pub(crate) struct GameLevelMap {
  pub(crate) grid: Option<NavigationGrid>,
  pub(crate) identity: u64,
}
