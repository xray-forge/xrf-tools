use serde::{Deserialize, Serialize};
use xrf_game_objects::EntityName;

/// Item of a loadout put together outside the definitions.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LoadoutItem {
  /// Entity of the item.
  pub entity: EntityName,
  /// Number of items. Each ammo item is a full box.
  pub count: u32,
}
