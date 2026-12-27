use crate::names::expression_fact::ExpressionFact;

/// Names of the facts conditions may read.
pub trait ExpressionNames {
  /// Returns the fact `name`, if it is declared.
  fn find_fact(&self, name: &str) -> Option<ExpressionFact>;

  /// Returns the declared name closest to the misspelt `name`, if any is close.
  fn find_closest_fact(&self, name: &str) -> Option<&str>;

  /// Returns the reason `fact`, which names definitions, does not take `definition`, if any.
  fn find_definition_problem(&self, fact: u32, definition: &str) -> Option<String>;
}
