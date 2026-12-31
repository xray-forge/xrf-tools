use crate::names::expression_functions::ExpressionFunctions;
use crate::names::expression_names::ExpressionNames;
use crate::operand::expression_role::ExpressionRole;

/// Names that a condition may use where it is written.
#[derive(Clone, Copy)]
pub struct ExpressionScope<'a> {
  pub facts: &'a dyn ExpressionNames,
  /// `None` where a condition reads facts alone.
  pub functions: Option<&'a dyn ExpressionFunctions>,
  /// Roles whose entity a condition may name.
  pub roles: &'a [ExpressionRole],
}

impl<'a> ExpressionScope<'a> {
  /// Creates the scope of a condition that reads `facts` alone.
  pub fn of_facts(facts: &'a dyn ExpressionNames) -> Self {
    Self {
      facts,
      functions: None,
      roles: &[],
    }
  }

  /// Returns the role named `name`, if a condition may name its entity.
  pub(crate) fn find_role(&self, name: &str) -> Option<&'a ExpressionRole> {
    self.roles.iter().find(|role| role.get_name() == name)
  }
}
