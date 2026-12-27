/// Type of a fact or of a function's answer, which decides what a condition may compare it with.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ExpressionType {
  /// Condition by itself, never compared.
  Boolean,
  Integer,
  /// Number with a fraction.
  Number,
  /// Name of a definition, or none.
  Definition,
  /// Object of the game, or none.
  Entity,
}
