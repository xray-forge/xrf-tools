use xrf_game_serialization::StateKey;

/// Id of a definition in the [`DefinitionTable`](crate::DefinitionTable) of its kind.
///
/// Its index holds within one game alone, so saves and digests use the definition's name.
pub trait DefinitionId: Copy {
  /// Key space by which a save names the ids, such as `effects`.
  const SPACE: &'static str;

  /// Creates the id of `key`, for the table alone: anything else asks the table for an id.
  fn from_key(key: StateKey) -> Self;

  /// Returns the key it is made of.
  fn get_key(self) -> StateKey;
}
