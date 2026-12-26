use std::fmt::Display;

/// Field setter of the section an [`crate::LtxWrite`] opened.
pub trait LtxSectionWrite {
  /// Sets a field to the text `value` displays as; pass a value that is not `Copy` by reference.
  fn set<K, V>(&mut self, key: K, value: V) -> &mut Self
  where
    K: AsRef<str>,
    V: Display;

  /// Sets a field when `value` is present, as [`Self::set`] does.
  fn set_optional<K, V>(&mut self, key: K, value: Option<V>) -> &mut Self
  where
    K: AsRef<str>,
    V: Display,
  {
    if let Some(value) = value {
      self.set(key, value);
    }

    self
  }
}
