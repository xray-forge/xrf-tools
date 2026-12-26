use crate::stores::offline_policy::OfflinePolicy;

/// Policy of state that an object keeps while offline: its rows end only when it is released.
///
/// Rows are saved under either policy.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Persistent;

impl OfflinePolicy for Persistent {
  const ENDS_OFFLINE: bool = false;
}
