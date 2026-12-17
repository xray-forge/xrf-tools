use std::time::Duration;

use crate::read::archive::game_state_check_part::GameStateCheckPart;

/// What `state_check` found on the loop thread: what a save's snapshot, a copy of every part it keeps, cost, and each
/// part written and read back.
#[derive(Clone, Debug)]
pub(crate) struct GameStateCheckReport {
  pub(crate) tick: u64,
  pub(crate) objects: usize,
  pub(crate) clone: Duration,
  pub(crate) parts: Vec<GameStateCheckPart>,
}
