use xrf_collections::BTreeMap;

use crate::assets::change::asset_change_work::AssetChangeWork;

/// Tickets issued and delivered so far, and the deliveries queued ahead of their turn.
#[derive(Default)]
pub(crate) struct AssetChangeOrderState {
  pub(crate) issued: u64,
  pub(crate) delivered: u64,
  pub(crate) is_delivering: bool,
  /// Deliveries queued ahead of their turn, by ticket number; `None` for a ticket dropped without one.
  pub(crate) ready: BTreeMap<u64, Option<AssetChangeWork>>,
}
