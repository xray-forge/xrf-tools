use serde::{Deserialize, Serialize};

use crate::item::item_place::ItemPlace;

/// External inventory change, taken by the loop at a tick, recorded and replayed. Objects are named by raw id. X-Ray
/// sends these as `GE_OWNERSHIP_TAKE`, `GEG_PLAYER_ITEM2SLOT` and its kin, `GE_OWNERSHIP_REJECT` and
/// `GEG_PLAYER_ACTIVATE_SLOT`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InventoryCommand {
  /// `owner` takes `item` from where the registry says it stands: off the ground, an owner with an eye only within
  /// pickup reach, or out of a box or a body it may search, as the actor menu moves one out of it. Every holder is
  /// alike to the registry, so the command names none: who may reach in is the search rule's.
  Take { owner: u64, item: u64 },
  /// `owner` puts `item` it holds into `holder`, an inventory box or a dead body it may search.
  Put { owner: u64, holder: u64, item: u64 },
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
  /// `owner`'s quick slot `slot`, numbered from 1 as its key, names `section`, or nothing with `None`, as the actor
  /// menu sets it.
  SetQuick {
    owner: u64,
    slot: u8,
    section: Option<String>,
  },
  /// `owner` uses an item its quick slot `slot` names (`kQUICK_USE_1` to `kQUICK_USE_4`), the one the slot resolves
  /// to as the tick takes it; then as `Use`.
  UseQuick { owner: u64, slot: u8 },
}
