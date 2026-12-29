use serde::{Deserialize, Serialize};
use xrf_game_objects::EntityName;

/// Creates a monster or stalker of `entity` online a few metres ahead of the player, as a script's `alife():create`
/// does: with the entity's visual, at full health. A stalker also gets a specific character and its visual.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameSpawnCommand {
  pub entity: EntityName,
}
