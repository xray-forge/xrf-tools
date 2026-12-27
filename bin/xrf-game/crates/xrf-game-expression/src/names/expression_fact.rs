use crate::names::expression_type::ExpressionType;

/// Fact as a condition refers to it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ExpressionFact {
  /// Number that [`ExpressionValues::get`](crate::ExpressionValues::get) takes.
  pub id: u32,
  pub r#type: ExpressionType,
}
