/// What a click in the search window asks of its host, which turns it into the game's commands: items by the ids the
/// window was given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiSearchAction {
  /// Take the searched item.
  Take { item: u64 },
  /// Put the carried item into the holder.
  Put { item: u64 },
  /// Take every searched item, as the actor menu's take all button does.
  TakeAll,
  /// Close the window, by its close button.
  Close,
}
