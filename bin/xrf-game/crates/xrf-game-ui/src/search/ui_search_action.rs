/// Click in the search window, for the host to turn into game commands; items have the ids the window was given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiSearchAction {
  /// Takes the searched item.
  Take { item: u64 },
  /// Puts the carried item into the holder.
  Put { item: u64 },
  /// Opens the item, of either side, in place of the holder.
  Open { item: u64 },
  /// Takes every searched item, as the actor menu's take all button does.
  TakeAll,
  /// Closes the window, by its close button.
  Close,
}
