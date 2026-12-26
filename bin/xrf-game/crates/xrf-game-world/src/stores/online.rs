use crate::stores::offline_policy::OfflinePolicy;

/// Policy of state that only an online object has: its rows end when it goes offline or is released.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Online;

impl OfflinePolicy for Online {
  const ENDS_OFFLINE: bool = true;
}
