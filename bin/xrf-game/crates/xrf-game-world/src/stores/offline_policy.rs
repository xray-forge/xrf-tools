/// What a [`crate::Store`]'s rows do as their object goes offline: every row ends at its object's release, and a store
/// of this policy decides whether it also ends as the object goes offline. A store names its policy in its type, so a
/// reader of the declaration knows whether rows of offline objects can be there.
pub trait OfflinePolicy {
  /// Whether an object's rows end as it goes offline, besides at its release.
  const ENDS_OFFLINE: bool;
}
