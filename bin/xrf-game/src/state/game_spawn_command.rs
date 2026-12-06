use serde::{Deserialize, Serialize};

/// Creates a monster of `section` online a few metres ahead of the player, as `alife():create` does from a script:
/// its class and visual from the section, at full health.
// todo: spawn stalkers once a created stalker picks its specific character in play.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameSpawnCommand {
  pub section: String,
}
