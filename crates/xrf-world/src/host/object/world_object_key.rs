/// Opaque object key that a scene only compares and orders.
///
/// A provider never reuses the key of a living object; a level's spawn uses each object's index.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WorldObjectKey(u64);

impl WorldObjectKey {
  /// Creates a key from a host value.
  pub fn new(raw: u64) -> Self {
    Self(raw)
  }

  /// Returns the host value.
  pub fn get_raw(self) -> u64 {
    self.0
  }
}
