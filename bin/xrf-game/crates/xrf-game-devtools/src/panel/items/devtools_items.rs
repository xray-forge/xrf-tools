use crate::panel::items::devtools_item::DevtoolsItem;
use crate::panel::items::devtools_items_request::DevtoolsItemsRequest;

/// Data of the items panel, which the game fills, and the requests it queues. The view records the items it drew
/// (`take_drawn`), so the game fetches only their pictures.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DevtoolsItems {
  /// Category titles, in listing order.
  pub categories: Vec<String>,
  /// Every item, by category, then name.
  pub items: Vec<DevtoolsItem>,
  /// Reason the list is empty, shown instead of it.
  pub absent: Option<String>,
  /// Reason items cannot be given now, shown on the disabled buttons, if so.
  pub give_refusal: Option<String>,
  drawn: Vec<usize>,
  asked: Vec<DevtoolsItemsRequest>,
}

impl DevtoolsItems {
  /// Queues `request` for the game.
  pub fn ask(&mut self, request: DevtoolsItemsRequest) {
    self.asked.push(request);
  }

  /// Takes the panel's requests since the last take, in order.
  pub fn take_asked(&mut self) -> Vec<DevtoolsItemsRequest> {
    std::mem::take(&mut self.asked)
  }

  /// Records the indices of the items one build drew, replacing the last build's.
  pub fn set_drawn(&mut self, drawn: Vec<usize>) {
    self.drawn = drawn;
  }

  /// Takes the indices of the items the last build drew.
  pub fn take_drawn(&mut self) -> Vec<usize> {
    std::mem::take(&mut self.drawn)
  }
}
