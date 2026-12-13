use crate::panel::items::devtools_item::DevtoolsItem;
use crate::panel::items::devtools_items_request::DevtoolsItemsRequest;

/// Items panel data as the game fills it: the categories and every item section in listing order, why none show or
/// why giving is refused, and what the view asks. The view tells which items it drew (`take_drawn`), so the game
/// fetches pictures for those alone. Plain data without egui types.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DevtoolsItems {
  /// Category titles, in listing order.
  pub categories: Vec<String>,
  /// Every item, by category, then name.
  pub items: Vec<DevtoolsItem>,
  /// Why the list is empty, shown in its place.
  pub absent: Option<String>,
  /// Why giving is refused now, shown on its disabled buttons; `None` while it may.
  pub give_refusal: Option<String>,
  drawn: Vec<usize>,
  asked: Vec<DevtoolsItemsRequest>,
}

impl DevtoolsItems {
  /// Queues `ask` for the game.
  pub fn ask(&mut self, ask: DevtoolsItemsRequest) {
    self.asked.push(ask);
  }

  /// Takes the panel's requests since the last take, in order.
  pub fn take_asked(&mut self) -> Vec<DevtoolsItemsRequest> {
    std::mem::take(&mut self.asked)
  }

  /// Records the indices of the items one build drew, in place of the last build's.
  pub fn set_drawn(&mut self, drawn: Vec<usize>) {
    self.drawn = drawn;
  }

  /// Takes the indices of the items the last build drew.
  pub fn take_drawn(&mut self) -> Vec<usize> {
    std::mem::take(&mut self.drawn)
  }
}
