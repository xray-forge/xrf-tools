use std::collections::{BTreeMap, BTreeSet};

use crate::digest::state_digest::StateDigest;
use crate::digest::state_hasher::StateHasher;

impl<T: StateDigest> StateDigest for Option<T> {
  /// Writes a tag, 0 for `None` and 1 for `Some`, then the value.
  fn digest(&self, hasher: &mut StateHasher) {
    match self {
      None => hasher.write_tag(0),
      Some(value) => {
        hasher.write_tag(1);
        value.digest(hasher);
      }
    }
  }
}

impl<T: StateDigest> StateDigest for [T] {
  /// Writes the length, then the items in order.
  fn digest(&self, hasher: &mut StateHasher) {
    hasher.write_length(self.len());

    for item in self {
      item.digest(hasher);
    }
  }
}

impl<T: StateDigest> StateDigest for Vec<T> {
  fn digest(&self, hasher: &mut StateHasher) {
    self.as_slice().digest(hasher);
  }
}

impl<T: StateDigest, const N: usize> StateDigest for [T; N] {
  /// Writes the items in order; the length is the type's.
  fn digest(&self, hasher: &mut StateHasher) {
    for item in self {
      item.digest(hasher);
    }
  }
}

impl<T: StateDigest> StateDigest for BTreeSet<T> {
  /// Writes the length, then the items in order.
  fn digest(&self, hasher: &mut StateHasher) {
    hasher.write_length(self.len());

    for item in self {
      item.digest(hasher);
    }
  }
}

impl<K: StateDigest, V: StateDigest> StateDigest for BTreeMap<K, V> {
  /// Writes the length, then each key and value in key order.
  fn digest(&self, hasher: &mut StateHasher) {
    hasher.write_length(self.len());

    for (key, value) in self {
      key.digest(hasher);
      value.digest(hasher);
    }
  }
}

impl<A: StateDigest, B: StateDigest> StateDigest for (A, B) {
  fn digest(&self, hasher: &mut StateHasher) {
    let (first, second) = self;

    first.digest(hasher);
    second.digest(hasher);
  }
}
