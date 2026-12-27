use crate::names::expression_functions::ExpressionFunctions;
use crate::names::expression_names::ExpressionNames;

/// What a condition may name where it is written.
#[derive(Clone, Copy)]
pub struct ExpressionScope<'a> {
  pub facts: &'a dyn ExpressionNames,
  /// `None` where a condition reads facts alone.
  pub functions: Option<&'a dyn ExpressionFunctions>,
  /// Whether the condition is evaluated for an entity, its `subject`.
  pub has_subject: bool,
}

impl<'a> ExpressionScope<'a> {
  /// Creates the scope of a condition that reads `facts` alone.
  pub fn of_facts(facts: &'a dyn ExpressionNames) -> Self {
    Self {
      facts,
      functions: None,
      has_subject: false,
    }
  }
}
