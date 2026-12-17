use std::fmt::{Display, Formatter, Result};

/// Why an inventory refused a change, as the engine's checks refuse it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InventoryRefusal {
  /// The object is gone, or its section makes no inventory item.
  NoItem,
  /// The holder keeps no inventory.
  NoOwner,
  /// The item is held by another than the one acting on it.
  HeldElsewhere,
  /// The item is not held by the one acting on it.
  NotHeld,
  /// Its section forbids taking it (`can_take`).
  CannotTake,
  /// The player would take it from beyond pickup reach.
  OutOfReach,
  /// A stalker would carry more than it may.
  TooHeavy,
  /// The slot does not exist, is taken, is not the item's, or the owner or its outfit forbids it.
  SlotRefused,
  /// The belt is not the owner's, the item does not hang there, or the belt is full.
  BeltRefused,
  /// The item already stands there.
  AlreadyThere,
  /// The slot is empty, or its item cannot be taken in hand.
  CannotActivate,
  /// The item is not eatable, none of it is left, or its owner is dead.
  CannotUse,
  /// The `inventory.use` guard refused the use.
  UseRefused,
  /// The one searching is dead.
  OwnerDead,
  /// What would be searched is neither an inventory box nor a dead stalker or trader.
  NotSearchable,
  /// The inventory box is closed.
  Closed,
  /// The box takes nothing in.
  CannotPut,
  /// The item is a quest item, which its owner neither drops nor puts away.
  QuestItem,
  /// The item in hand stands in a slot that a drop never empties (`slot_persistent_N`).
  SlotPersistent,
  /// The `inventory.drop` guard refused a drop the game's rule allows.
  DropRefused,
  /// The `inventory.search` guard refused the search.
  SearchRefused,
  /// The owner holds nothing in hand.
  HandEmpty,
  /// No quick slot has that number: they run from 1 to 4.
  NoQuickSlot,
  /// The quick slot names no section.
  QuickSlotEmpty,
  /// None of the quick slot's section is carried on the belt or in the ruck with a use left.
  NoneCarried,
}

impl Display for InventoryRefusal {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
    formatter.write_str(match self {
      Self::NoItem => "it is no inventory item",
      Self::NoOwner => "its holder keeps no inventory",
      Self::HeldElsewhere => "another holds it",
      Self::NotHeld => "it is not held there",
      Self::CannotTake => "it cannot be taken",
      Self::OutOfReach => "it lies beyond reach",
      Self::TooHeavy => "it weighs more than its holder may carry",
      Self::SlotRefused => "the slot does not take it",
      Self::BeltRefused => "the belt does not take it",
      Self::AlreadyThere => "it is there already",
      Self::CannotActivate => "the slot holds nothing to take in hand",
      Self::CannotUse => "it cannot be used, none of it is left, or its owner is dead",
      Self::UseRefused => "the use guard refused it",
      Self::OwnerDead => "the one searching is dead",
      Self::NotSearchable => "it is neither an inventory box nor a dead body",
      Self::Closed => "it is closed",
      Self::CannotPut => "it takes nothing in",
      Self::QuestItem => "it is a quest item",
      Self::SlotPersistent => "its slot always keeps what it holds",
      Self::DropRefused => "the drop guard refused it",
      Self::SearchRefused => "the search guard refused it",
      Self::HandEmpty => "nothing is in hand",
      Self::NoQuickSlot => "there is no such quick slot",
      Self::QuickSlotEmpty => "the quick slot names nothing",
      Self::NoneCarried => "none of it is carried with a use left",
    })
  }
}
