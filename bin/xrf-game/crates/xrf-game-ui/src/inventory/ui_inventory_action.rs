/// What a click in the inventory window asks of its host, which turns it into the game's command: items by the ids the
/// window was given, quick slots numbered from 1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UiInventoryAction {
  /// Eat, drink or apply the item.
  Use { item: u64 },
  /// Drop the item.
  Drop { item: u64 },
  /// Name the section of an item in the quick slot, as dropping the item on the slot does.
  SetQuick { slot: u8, section: String },
  /// Empty the quick slot.
  ClearQuick { slot: u8 },
  /// Close the window, by its close button.
  Close,
}
