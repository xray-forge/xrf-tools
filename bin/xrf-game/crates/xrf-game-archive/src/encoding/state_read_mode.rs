/// Reaction of a reader to a save that differs from the types.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StateReadMode {
  /// Skips an unknown field and gives a missing one its default, with a note for each, so older and newer saves load.
  Tolerant,
  /// Fails on an unknown or missing field, as tests need to find a write and a read that differ.
  Strict,
}
