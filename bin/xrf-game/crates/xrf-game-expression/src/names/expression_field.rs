use std::sync::Arc;

use crate::names::expression_type::ExpressionType;

/// Value that what a condition is evaluated for carries, as a text names it: the `killer` of a death, the `amount` of
/// a hit.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExpressionField {
  pub name: Arc<str>,
  pub r#type: ExpressionType,
  /// Whether it may hold nothing, as after a death without a killer.
  pub is_optional: bool,
}

impl ExpressionField {
  /// Name of the field of whom or what an event is about.
  pub const SUBJECT: &'static str = "subject";

  /// Creates the field `name`, which always holds a value.
  pub fn new(name: &str, r#type: ExpressionType) -> Self {
    Self {
      name: Arc::from(name),
      r#type,
      is_optional: false,
    }
  }

  /// Creates the field `name`, which may hold nothing.
  pub fn optional(name: &str, r#type: ExpressionType) -> Self {
    Self {
      is_optional: true,
      ..Self::new(name, r#type)
    }
  }
}
