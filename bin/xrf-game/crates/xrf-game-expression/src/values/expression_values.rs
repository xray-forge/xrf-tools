use crate::values::expression_value::ExpressionValue;

/// Current values of the facts conditions read.
pub trait ExpressionValues {
  /// Returns the value of the fact numbered `fact`, or `None` when it names nothing.
  fn get(&self, fact: u32) -> Option<ExpressionValue<'_>>;
}
