use xrf_game_definition::DefinitionValueType;

/// Kind of a declared function, which decides what it may do.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GameFunctionKind {
  /// Answers yes or no and changes nothing.
  Condition,
  /// Answers a value of this type and changes nothing. An optional one may be missing for an object it is for.
  Value {
    r#type: DefinitionValueType,
    is_optional: bool,
  },
  /// Changes the game.
  Action,
}
