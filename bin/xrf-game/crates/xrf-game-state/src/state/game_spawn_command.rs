use serde::{Deserialize, Serialize};

/// Creates a monster or stalker of `section` online a few metres ahead of the player, as `alife():create` does from a
/// script: its class and visual from the section, at full health.
// todo: pick a created stalker's specific character in play, whose visual and profile it then wears.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameSpawnCommand {
  pub section: String,
}
