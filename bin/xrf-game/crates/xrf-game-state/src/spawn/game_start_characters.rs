use std::time::Duration;

use xrf_character::Characters;
use xrf_game_config::ConfigIssues;

/// Every specific character and profile as a new game's start takes them, already read, with what their reading said,
/// which the start logs among its own.
pub(crate) struct GameStartCharacters {
  pub(crate) characters: Characters,
  /// What did not read, in order.
  pub(crate) issues: ConfigIssues,
  /// How long the reading took.
  pub(crate) elapsed: Duration,
}
