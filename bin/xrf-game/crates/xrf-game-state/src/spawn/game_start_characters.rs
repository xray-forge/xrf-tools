use std::time::Duration;

use xrf_character::Characters;
use xrf_game_config::ConfigIssues;

/// Specific characters and profiles, read before a new game's start, with the issues of that read, which the start
/// logs.
pub struct GameStartCharacters {
  pub characters: Characters,
  /// Issues in the order they were found.
  pub issues: ConfigIssues,
  /// Duration of the read.
  pub elapsed: Duration,
}
