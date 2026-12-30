use serde::{Deserialize, Serialize};
use xrf_game_objects::EntityName;

/// Change to one owner's inventory from outside the simulation, applied at a tick, recorded and replayed.
///
/// The command is sent for its owner, so it names only the objects it moves, by raw id. X-Ray sends these as
/// `GE_OWNERSHIP_TAKE`, `GEG_PLAYER_ITEM2SLOT` and its kin, `GE_OWNERSHIP_REJECT` and `GEG_PLAYER_ACTIVATE_SLOT`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum InventoryCommand {
  /// Takes `item` off the ground, or out of a box, a body or a bag the owner may search.
  ///
  /// An owner with an eye must be within pickup reach of an item on the ground. The registry knows the holder of the
  /// item, so the command does not name it.
  Take { item: u64 },
  /// Takes every item of `holder`, an inventory box, a dead body or a bag, in the registry's order. An item the owner
  /// may not take stays, and the next is tried.
  TakeAll { holder: u64 },
  /// Puts `item` into `holder`, an inventory box, a dead body or an item that holds others, which the owner may search.
  /// Quest items go only into what the owner carries itself.
  Put { holder: u64, item: u64 },
  /// Moves `item`, which the owner holds, to the slot of that name, or to the pack for `None`.
  Move { item: u64, slot: Option<String> },
  /// Drops `item` on the ground ahead of the owner. A quest item needs the `inventory.drop` guard to allow it.
  Drop { item: u64 },
  /// Drops the item in the owner's hand at the time of the tick, as `Drop` does (`kDROP`). An item from a slot
  /// that keeps it on a drop also needs the guard to allow it.
  DropActive,
  /// Takes in hand the item of the next of `slots`, by name, that holds one, after the slot in hand. The item of one of
  /// them is put away when no other holds one, and any item in hand when `slots` is empty.
  Activate { slots: Vec<String> },
  /// Uses `item`, eating or drinking it (`GEG_PLAYER_ITEM_EAT`). The inventory only checks the use. The game applies it
  /// and its effects at the next tick.
  Use { item: u64 },
  /// Assigns `entity` to quick slot `slot`, numbered from 1 as its key, or empties the slot for `None`.
  SetQuick { slot: u8, entity: Option<EntityName> },
  /// Uses the item that quick slot `slot` finds at the time of the tick, as `Use` does (`kQUICK_USE_1` to
  /// `kQUICK_USE_4`).
  UseQuick { slot: u8 },
}
