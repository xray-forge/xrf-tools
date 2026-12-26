/// Table of game data that state refers to by index, such as effects by `EffectId`, and a save by key.
///
/// An index is valid within one game only, while a key survives a table that grows or is reordered. Indexes run from 0
/// to the count, so a save's header can list every key.
pub trait StateKeySpace {
  /// Returns the table's name in references, such as `effects`.
  fn get_space(&self) -> &'static str;

  /// Returns the key of the entry at `index`.
  fn find_key(&self, index: u32) -> Option<&str>;

  /// Returns the index of the entry named `key`.
  fn find_index(&self, key: &str) -> Option<u32>;

  /// Returns the number of entries.
  fn get_count(&self) -> u32;
}
