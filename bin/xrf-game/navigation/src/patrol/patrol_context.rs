use crate::navigation::navigation::Navigation;

/// Per-step patrol context: the game's seed for drawing forks, and navigation, whose moves the patrol requests and
/// whose statuses it reads.
pub struct PatrolContext<'a> {
  pub seed: u64,
  pub navigation: &'a mut Navigation,
}
