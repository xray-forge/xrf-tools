use serde::{Deserialize, Serialize};

/// Creates a monster or stalker of `section` online a few metres ahead of the player, as a script's `alife():create`
/// does: with the section's class and visual, at full health. A stalker also gets a specific character and its visual.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameSpawnCommand {
  pub section: String,
}
