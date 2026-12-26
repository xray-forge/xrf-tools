use serde::{Deserialize, Serialize};

use crate::state::game_control::GameControl;

/// Control of one creature, by raw id: sent by the player's keys and windows, the console, or a peer for its creature.
///
/// Refused without any change for an id without an object, and, except for inventory commands, for a creature without
/// an intent.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameControlCommand {
  pub creature: u64,
  pub control: GameControl,
}
