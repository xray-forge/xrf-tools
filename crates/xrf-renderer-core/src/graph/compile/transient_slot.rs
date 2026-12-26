/// Pool slot of a transient for the frame: the `ordinal`th resource of its key.
///
/// Transients of the same key share a slot when their lifetimes do not overlap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TransientSlot<K> {
  pub key: K,
  pub ordinal: usize,
  /// First and last surviving pass using it, as positions in the compiled order.
  pub first: usize,
  pub last: usize,
}
