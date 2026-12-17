use serde::{Deserialize, Serialize};

use crate::item::item_place::ItemPlace;

/// External change of one owner's inventory, taken by the loop at a tick, recorded and replayed; the owner is the
/// creature the command is sent for, so the command names only the objects it moves. Objects are named by raw id.
/// X-Ray sends these as `GE_OWNERSHIP_TAKE`, `GEG_PLAYER_ITEM2SLOT` and its kin, `GE_OWNERSHIP_REJECT` and
/// `GEG_PLAYER_ACTIVATE_SLOT`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum InventoryCommand {
  /// The owner takes `item` from where the registry says it stands: off the ground, an owner with an eye only within
  /// pickup reach, or out of a box or a body it may search, as the actor menu moves one out of it. Every holder is
  /// alike to the registry, so the command names none: who may reach in is the search rule's.
  Take { item: u64 },
  /// The owner takes every item `holder`, an inventory box or a dead body it may search, holds as the tick takes it,
  /// each as `Take` would in the registry's order, as the actor menu's take all does: one it may not take stays and the
  /// next is tried.
  TakeAll { holder: u64 },
  /// The owner puts `item` it holds into `holder`, an inventory box or a dead body it may search; never a quest item.
  Put { holder: u64, item: u64 },
  /// The owner moves `item` it holds to `place`.
  Move { item: u64, place: ItemPlace },
  /// The owner drops `item` it holds onto the ground ahead of it; a quest item only where the
  /// `inventory.drop` guard lets it.
  Drop { item: u64 },
  /// The owner drops the item it holds in hand as the tick takes it, then as `Drop` (`kDROP`); one in a persistent
  /// slot likewise only where the guard lets it.
  DropActive,
  /// The owner takes `slot`'s item in hand, or puts it away; slot 0 puts away whatever is.
  Activate { slot: u8 },
  /// The owner uses `item` it holds, eats or drinks it (`GEG_PLAYER_ITEM_EAT`). The inventory only checks it: the game
  /// makes it at its next tick, applying the item's effects as it takes a use.
  Use { item: u64 },
  /// The owner's quick slot `slot`, numbered from 1 as its key, names `section`, or nothing with `None`, as the actor
  /// menu sets it.
  SetQuick { slot: u8, section: Option<String> },
  /// The owner uses an item its quick slot `slot` names (`kQUICK_USE_1` to `kQUICK_USE_4`), the one the slot resolves
  /// to as the tick takes it; then as `Use`.
  UseQuick { slot: u8 },
}
