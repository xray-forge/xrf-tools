use xrf_game_expression::ExpressionRead;

/// Field of a part that takes its value from the game as it plays.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DefinitionRead {
  /// Path of the field in the part.
  pub path: String,
  pub read: ExpressionRead,
  /// Whether the part holds another value in its place, until it is read again with the one that the game has.
  pub is_filled_later: bool,
}
