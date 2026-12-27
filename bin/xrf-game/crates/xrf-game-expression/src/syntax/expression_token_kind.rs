use crate::syntax::comparison_operator::ComparisonOperator;

/// Kind of a token.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ExpressionTokenKind {
  /// Name of a fact, a definition or a function.
  Name,
  Number,
  Comparison(ComparisonOperator),
  And,
  Or,
  Not,
  True,
  False,
  OpenBracket,
  CloseBracket,
  Comma,
}
