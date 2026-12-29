use serde::{Deserialize, Serialize};
use xrf_game_inventory::LoadoutChoice;

/// Order to give a creature a loadout.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameLoadoutCommand {
  /// Raw id of the creature.
  pub owner: u64,
  pub loadout: LoadoutChoice,
  /// Whether what the creature holds goes first, but for quest items.
  pub is_replacing: bool,
}
