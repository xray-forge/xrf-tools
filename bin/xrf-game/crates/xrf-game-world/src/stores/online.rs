use crate::stores::offline_policy::OfflinePolicy;

/// The policy of state only an online object has: its rows end as it goes offline and at its release, so a store of it
/// holds online objects alone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Online;

impl OfflinePolicy for Online {
  const ENDS_OFFLINE: bool = true;
}
