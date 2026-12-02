/// Opaque object key a scene compares and orders but never interprets. A provider never reuses a key for another object
/// while it lives; a level's spawn uses each object's index.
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
