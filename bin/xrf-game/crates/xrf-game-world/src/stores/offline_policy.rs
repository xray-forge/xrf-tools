/// Policy of a [`crate::Store`] for the rows of an object that goes offline. Every row ends when its object is
/// released.
pub trait OfflinePolicy {
  /// Whether an object's rows also end when it goes offline.
  const ENDS_OFFLINE: bool;
}
