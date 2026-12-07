use crate::config::navigation_config::NavigationConfig;
use crate::state::navigation_stores::NavigationStores;

/// Per-step patrol context: the navigation configs, whose patrols the followers walk, the world's navigation stores,
/// whose routes it writes, whose moves the patrol requests and whose statuses it reads, and the game's seed for drawing
/// forks.
pub struct PatrolContext<'a> {
  pub config: &'a NavigationConfig,
  pub stores: &'a mut NavigationStores,
  pub seed: u64,
}
