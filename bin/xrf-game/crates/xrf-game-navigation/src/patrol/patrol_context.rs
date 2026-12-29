use xrf_game_graph::GamePatrols;

use crate::state::navigation_stores::NavigationStores;

/// Inputs of a patrol step: the played level's patrols, the stores whose routes it writes and paths it reads, and the
/// game's seed for drawing forks.
pub struct PatrolContext<'a> {
  pub patrols: &'a GamePatrols,
  pub stores: &'a mut NavigationStores,
  pub seed: u64,
}
