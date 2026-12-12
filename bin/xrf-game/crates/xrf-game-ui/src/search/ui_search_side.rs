use crate::search::ui_search_action::UiSearchAction;

/// One side of the search window, which names its list and the button each of its items has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum UiSearchSide {
  /// The player's, whose items are put into the holder.
  Carried,
  /// The searched holder's, whose items are taken.
  Searched,
}

impl UiSearchSide {
  /// Returns the side's list name, unique in the window.
  pub(crate) fn get_id(self) -> &'static str {
    match self {
      Self::Carried => "ui_search_carried",
      Self::Searched => "ui_search_held",
    }
  }

  /// Returns the label of each item's button.
  pub(crate) fn get_button(self) -> &'static str {
    match self {
      Self::Carried => "Put",
      Self::Searched => "Take",
    }
  }

  /// Returns what a click on `item`'s button asks.
  pub(crate) fn ask(self, item: u64) -> UiSearchAction {
    match self {
      Self::Carried => UiSearchAction::Put { item },
      Self::Searched => UiSearchAction::Take { item },
    }
  }
}
