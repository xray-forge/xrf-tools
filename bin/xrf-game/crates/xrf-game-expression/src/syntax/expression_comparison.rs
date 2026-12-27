use crate::syntax::comparison_operator::ComparisonOperator;
use crate::syntax::expression_token::ExpressionToken;

/// Operator with the value after it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ExpressionComparison<'t> {
  pub(crate) operator: ComparisonOperator,
  pub(crate) value: ExpressionToken<'t>,
}
