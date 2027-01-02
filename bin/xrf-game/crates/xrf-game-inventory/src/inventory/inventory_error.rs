use std::error::Error;
use std::fmt::{Display, Formatter, Result};

/// Reason why the inventory refused a change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InventoryError {
  /// No object has that id, such as one that is gone.
  NoObject,
  /// Entity makes no inventory item.
  NoItem,
  /// Ammo has no box size, so no box holds its rounds.
  NoBoxSize,
  /// Game has no free id for a new object.
  NoFreeId,
  /// Owner keeps no inventory.
  NoOwner,
  /// Item is held by another object.
  HeldElsewhere,
  /// Item is not held by the owner.
  NotHeld,
  /// Definition of the item forbids taking it (`can_take`).
  CannotTake,
  /// Item is beyond pickup reach, or the searched holder beyond search reach, of an owner with an eye.
  OutOfReach,
  /// Owner limited by weight would carry more than it may, or a container would.
  TooHeavy,
  /// No definition declares the slot.
  NoSlot,
  /// Slot does not take the item, or has no place left for the owner, as one closed by what it wears.
  SlotRefused,
  /// Item is already at that place.
  AlreadyThere,
  /// Slot is empty, or its item cannot be taken in hand.
  CannotActivate,
  /// Item is not eatable or has no use left, or its owner is dead or offline.
  CannotUse,
  /// Use refused by the `inventory.use` guard.
  UseRefused,
  /// Searching owner is dead.
  OwnerDead,
  /// Item is put into itself, or into what it carries.
  InsideItself,
  /// Holder is neither an inventory box, a dead creature with an inventory, nor an item that holds others.
  NotSearchable,
  /// Inventory box is closed.
  Closed,
  /// Box accepts no items.
  CannotPut,
  /// Quest item, which its owner may neither drop nor put away.
  QuestItem,
  /// Item in hand comes from a slot that a drop never empties (`is_kept_on_drop`).
  KeptOnDrop,
  /// Drop refused by the `inventory.drop` guard, though the game's rule allows it.
  DropRefused,
  /// Search refused by the `inventory.search` guard.
  SearchRefused,
  /// Owner has nothing in hand.
  HandEmpty,
  /// No quick slot has that number. Quick slots run from 1 to 4.
  NoQuickSlot,
  /// Quick slot is empty.
  QuickSlotEmpty,
  /// No item of the quick slot's entity with a use left is in the pack or a slot that is not drawn.
  NoneCarried,
  /// No definition declares the loadout.
  NoLoadout,
  /// Entity in the loadout makes no inventory item.
  NoLoadoutItem,
  /// Owner has only `held` money of the `amount` to take.
  NotEnoughMoney { held: u32, amount: u32 },
}

impl Display for InventoryError {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
    formatter.write_str(match self {
      Self::NotEnoughMoney { held, amount } => return write!(formatter, "it has {held} money, less than {amount}"),
      Self::NoObject => "it is gone",
      Self::NoItem => "it is no inventory item",
      Self::NoBoxSize => "it has no box size",
      Self::NoFreeId => "the game has no free id for it",
      Self::NoLoadout => "no definition declares the loadout",
      Self::NoLoadoutItem => "it lists an entity that makes no item",
      Self::NoOwner => "the owner keeps no inventory",
      Self::HeldElsewhere => "another holds it",
      Self::NotHeld => "it is not held there",
      Self::CannotTake => "it cannot be taken",
      Self::OutOfReach => "it lies beyond reach",
      Self::TooHeavy => "it weighs more than there is room for",
      Self::NoSlot => "there is no such slot",
      Self::SlotRefused => "the slot does not take it or has no place left",
      Self::AlreadyThere => "it is there already",
      Self::CannotActivate => "no slot asked for holds anything to take in hand",
      Self::CannotUse => "it cannot be used, none of it is left, or its owner is dead or offline",
      Self::UseRefused => "the use guard refused it",
      Self::OwnerDead => "the one searching is dead",
      Self::NotSearchable => "it is no inventory box, dead body or item that holds others",
      Self::InsideItself => "it cannot go into itself",
      Self::Closed => "it is closed",
      Self::CannotPut => "it takes nothing in",
      Self::QuestItem => "it is a quest item",
      Self::KeptOnDrop => "its slot always keeps what it holds",
      Self::DropRefused => "the drop guard refused it",
      Self::SearchRefused => "the search guard refused it",
      Self::HandEmpty => "nothing is in hand",
      Self::NoQuickSlot => "there is no such quick slot",
      Self::QuickSlotEmpty => "the quick slot names nothing",
      Self::NoneCarried => "none of it is carried with a use left",
    })
  }
}

impl Error for InventoryError {}
