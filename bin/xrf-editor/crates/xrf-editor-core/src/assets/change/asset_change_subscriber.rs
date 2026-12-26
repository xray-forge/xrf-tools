use crate::assets::{AssetChangeEvent, AssetMountState};

/// Backend subscriber to commits and to derivations that finish after them, notified once the sessions moved and before
/// any page.
pub trait AssetChangeSubscriber: Send + Sync {
  /// Receives a change in publication order, on the thread that made it or on one delivering an earlier change.
  /// `assets` already publishes the new snapshot.
  fn take_change(&self, assets: &AssetMountState, event: &AssetChangeEvent);
}
