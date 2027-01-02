/// Kind of subject a function is called on.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GameFunctionSubjectKind {
  /// Nothing: the function is about the world, and its parameters are all its arguments.
  None,
  /// Object of the game.
  Object,
  /// Object of the game where a call names one, else nothing.
  OptionalObject,
}
