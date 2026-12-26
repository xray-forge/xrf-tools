use crate::search::ui_search_action::UiSearchAction;

/// Side of the search window, which sets its list's name and its items' button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum UiSearchSide {
  /// Player's side, whose items are put into the holder.
  Carried,
  /// Searched holder's side, whose items are taken.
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

  /// Returns the action of a click on the button of `item`.
  pub(crate) fn ask(self, item: u64) -> UiSearchAction {
    match self {
      Self::Carried => UiSearchAction::Put { item },
      Self::Searched => UiSearchAction::Take { item },
    }
  }
}
