use serde::{Deserialize, Serialize};

/// Creates a monster or stalker of `section` online a few metres ahead of the player, as a script's `alife():create`
/// does: with the section's class and visual, at full health.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameSpawnCommand {
  // todo: pick a created stalker's specific character in play, whose visual and profile it then wears.
  pub section: String,
}
