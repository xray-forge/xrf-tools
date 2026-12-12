use crate::loot::ui_loot_action::UiLootAction;

/// One side of the loot window, which names its list and the button each of its items has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum UiLootSide {
  /// The player's, whose items are put into the holder.
  Carried,
  /// The searched holder's, whose items are taken.
  Searched,
}

impl UiLootSide {
  /// Returns the side's list name, unique in the window.
  pub(crate) fn get_id(self) -> &'static str {
    match self {
      Self::Carried => "ui_loot_carried",
      Self::Searched => "ui_loot_searched",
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
  pub(crate) fn ask(self, item: u64) -> UiLootAction {
    match self {
      Self::Carried => UiLootAction::Put { item },
      Self::Searched => UiLootAction::Take { item },
    }
  }
}
