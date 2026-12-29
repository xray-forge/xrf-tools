use serde::{Deserialize, Serialize};

/// Item of a loadout put together outside the definitions.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LoadoutItem {
  /// Section of the item.
  pub section: String,
  /// Number of items. Each ammo item is a full box.
  pub count: u32,
}
