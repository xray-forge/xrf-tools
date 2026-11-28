/// What names one object a scene stands, opaque to the world: it compares keys, orders them and hands them back, and
/// reads nothing into them. While a feed lives, a key is never reused for another object, so a key that stands and is
/// read again is the same object. A level's own spawn is keyed by each object's index among its spawned objects.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WorldObjectKey(u64);

impl WorldObjectKey {
  /// The key a host names an object by.
  pub fn new(raw: u64) -> Self {
    Self(raw)
  }

  /// The value the host named it by.
  pub fn get_raw(self) -> u64 {
    self.0
  }
}
