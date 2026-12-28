use crate::names::expression_entity_argument::ExpressionEntityArgument;
use crate::names::expression_type::ExpressionType;

/// Function as a condition refers to it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ExpressionFunction {
  /// Type of its answer.
  pub r#type: ExpressionType,
  /// Whether it is asked of an entity, its first argument.
  pub entity: ExpressionEntityArgument,
}
