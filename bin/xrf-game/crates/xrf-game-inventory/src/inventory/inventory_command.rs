use serde::{Deserialize, Serialize};

use crate::item::item_place::ItemPlace;

/// External inventory change, taken by the loop at a tick, recorded and replayed. Objects are named by raw id. X-Ray
/// sends these as `GE_OWNERSHIP_TAKE`, `GEG_PLAYER_ITEM2SLOT` and its kin, `GE_OWNERSHIP_REJECT` and
/// `GEG_PLAYER_ACTIVATE_SLOT`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InventoryCommand {
  /// `owner` takes `item` from the world; the player only within pickup reach.
  Take { owner: u64, item: u64 },
  /// `owner` moves `item` it holds to `place`.
  Move { owner: u64, item: u64, place: ItemPlace },
  /// `owner` drops `item` it holds onto the ground ahead of it.
  Drop { owner: u64, item: u64 },
  /// `owner` takes `slot`'s item in hand, or puts it away; slot 0 puts away whatever is.
  Activate { owner: u64, slot: u8 },
  /// A new item of `section` is made in `owner`'s hands, as a script's `alife():create` with a parent.
  Give { owner: u64, section: String },
  /// `owner` uses `item` it holds, eats or drinks it (`GEG_PLAYER_ITEM_EAT`). The inventory only checks it: the game
  /// makes it at its next tick, applying the item's effects as it takes a use.
  Use { owner: u64, item: u64 },
}
