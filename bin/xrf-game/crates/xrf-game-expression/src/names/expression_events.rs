use crate::names::expression_field::ExpressionField;

/// Events whose fields a condition may name where it is evaluated for one.
pub trait ExpressionEvents {
  /// Returns the fields of the event `name`, or `None` when it is not declared.
  fn find_fields(&self, name: &str) -> Option<&[ExpressionField]>;

  /// Returns the names of the events that have the field `field`.
  fn list_with_field(&self, field: &str) -> Vec<&str>;
}
