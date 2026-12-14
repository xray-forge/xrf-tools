use crate::stores::offline_policy::OfflinePolicy;

/// The policy of state an object keeps while offline: its rows outlive going offline and end only at its release.
/// Every row is saved either way.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Persistent;

impl OfflinePolicy for Persistent {
  const ENDS_OFFLINE: bool = false;
}
