use std::time::Duration;

use crate::read::state_check::game_state_check_part::GameStateCheckPart;

/// Result of `state_check`: the time of the snapshot and the check of each part.
#[derive(Clone, Debug)]
pub(crate) struct GameStateCheckReport {
  pub(crate) tick: u64,
  pub(crate) objects: usize,
  pub(crate) clone: Duration,
  pub(crate) parts: Vec<GameStateCheckPart>,
}
