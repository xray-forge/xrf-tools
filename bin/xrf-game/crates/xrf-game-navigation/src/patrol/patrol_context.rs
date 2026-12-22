use xrf_game_graph::GamePatrols;

use crate::state::navigation_stores::NavigationStores;

/// Per-step patrol context: the spawn's patrols, which the followers walk, the world's navigation stores, whose routes
/// it writes and whose paths it reads for how each walk stands, and the game's seed for drawing forks.
pub struct PatrolContext<'a> {
  pub patrols: &'a GamePatrols,
  pub stores: &'a mut NavigationStores,
  pub seed: u64,
}
