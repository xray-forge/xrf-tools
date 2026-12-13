/// A table of game data that state refers to by index, as effects by `EffectId`, which a save names by key: the index
/// holds only within one game, the key across a table that grew or moved. Its entries are indexed from 0 to its count,
/// so a save's header can list every key the game knew.
pub trait StateKeySpace {
  /// The name its references write, as `effects`.
  fn get_space(&self) -> &'static str;

  /// Returns the key of the entry at `index`.
  fn find_key(&self, index: u32) -> Option<&str>;

  /// Returns the index of the entry named `key`.
  fn find_index(&self, key: &str) -> Option<u32>;

  /// How many entries it holds, indexed from 0.
  fn get_count(&self) -> u32;
}
