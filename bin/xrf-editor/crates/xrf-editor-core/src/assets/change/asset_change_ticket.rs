use std::sync::Arc;

use crate::assets::change::AssetChangeOrder;

/// Place of an event in [`AssetChangeOrder`]. Dropping it undelivered gives the place up, so a failed fan-out never
/// blocks later events.
pub(crate) struct AssetChangeTicket {
  order: Arc<AssetChangeOrder>,
  number: Option<u64>,
}

impl AssetChangeTicket {
  /// Creates the ticket numbered `number` in `order`.
  pub(crate) fn new(order: Arc<AssetChangeOrder>, number: u64) -> Self {
    Self {
      order,
      number: Some(number),
    }
  }

  /// Runs `delivery` in this ticket's turn, here or on the thread already delivering earlier ones.
  pub(crate) fn deliver(mut self, delivery: impl FnOnce() + Send + 'static) {
    if let Some(number) = self.number.take() {
      self.order.file(number, Some(Box::new(delivery)));
    }
  }
}

impl Drop for AssetChangeTicket {
  fn drop(&mut self) {
    if let Some(number) = self.number.take() {
      log::warn!("A change event was given up undelivered; the events after it go out without it");

      self.order.file(number, None);
    }
  }
}
