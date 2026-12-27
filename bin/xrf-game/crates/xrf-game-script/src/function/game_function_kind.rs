use xrf_game_definition::DefinitionValueType;

/// Kind of a declared function, which decides what it may do.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GameFunctionKind {
  /// Answers yes or no and changes nothing.
  Condition,
  /// Answers a value of this type and changes nothing.
  Value(DefinitionValueType),
  /// Changes the game.
  Action,
}
