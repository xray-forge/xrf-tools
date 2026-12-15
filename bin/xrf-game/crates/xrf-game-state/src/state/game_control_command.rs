use serde::{Deserialize, Serialize};

use crate::state::game_control::GameControl;

/// What the creature `creature`, by raw id, is told: the player's from its keys and windows, the console's for the
/// owner it names, any other sender's for its own creature. The state refuses one for an id naming no object, and every
/// control but an inventory change for a creature with no intent, changing nothing.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameControlCommand {
  pub creature: u64,
  pub control: GameControl,
}
