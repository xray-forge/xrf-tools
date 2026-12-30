/// Click in the inventory window, for the host to turn into a game command.
///
/// Items have the ids the window was given; quick slots are numbered from 1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UiInventoryAction {
  /// Eats, drinks or applies the item.
  Use { item: u64 },
  /// Opens the item to show what is in it.
  Open { item: u64 },
  /// Drops the item.
  Drop { item: u64 },
  /// Puts the item's entity in the quick slot, as dropping the item on the slot does.
  SetQuick { slot: u8, entity: String },
  /// Empties the quick slot.
  ClearQuick { slot: u8 },
  /// Closes the window, by its close button.
  Close,
}
