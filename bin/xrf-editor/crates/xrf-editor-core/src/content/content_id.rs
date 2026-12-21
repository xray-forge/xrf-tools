use xrf_hash::ContentKey;

/// Content as the store names it: the XXH3-128 of its bytes, so the same bytes put twice are held once.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ContentId([u8; 16]);

impl ContentId {
  /// The id `bytes` are held under.
  pub fn of(bytes: &[u8]) -> Self {
    Self(ContentKey::of(bytes))
  }
}
