use crate::assets::{AssetFanOut, AssetMountState};
use crate::session::{Session, SessionChange};

/// Sessions the asset state moves to the next snapshot after every commit.
pub(crate) trait SessionSubscriber: Send + Sync {
  /// Moves every opening to the snapshot of `fan_out` and returns the change of each one that moved or could not.
  /// Openings already at that revision are skipped.
  fn follow_in(&self, assets: &AssetMountState, fan_out: &AssetFanOut) -> Vec<SessionChange>;
}

impl<T: Send + Sync + 'static> SessionSubscriber for Session<T> {
  fn follow_in(&self, assets: &AssetMountState, fan_out: &AssetFanOut) -> Vec<SessionChange> {
    Self::follow_in(self, assets, fan_out).into_iter().collect()
  }
}
