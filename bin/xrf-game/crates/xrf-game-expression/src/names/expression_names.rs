use crate::names::expression_fact::ExpressionFact;

/// Names of the facts that conditions may read and actions may set.
pub trait ExpressionNames {
  /// Returns the fact `name`, if it is declared.
  fn find_fact(&self, name: &str) -> Option<ExpressionFact>;

  /// Returns whether the fact `name` is declared by a definition that was refused, so the name is no mistake.
  fn is_refused(&self, name: &str) -> bool;

  /// Returns the declared name closest to the misspelt `name`, if any is close.
  fn find_closest_fact(&self, name: &str) -> Option<&str>;

  /// Returns the reason `fact`, which names definitions, does not take `definition`, if any.
  fn find_definition_problem(&self, fact: u32, definition: &str) -> Option<String>;

  /// Returns the kind of the definitions that `fact` names, or `None` for a fact that names none.
  fn find_definition_kind(&self, fact: u32) -> Option<&str>;

  /// Returns the reason a definition cannot set the fact `name` to the value `text` writes, or to `true` without one,
  /// if any. An undeclared fact has none, as whatever names it is refused for that.
  fn find_value_problem(&self, name: &str, text: Option<&str>) -> Option<String>;
}
