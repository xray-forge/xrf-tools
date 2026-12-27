use crate::select::select_case::SelectCase;
use crate::values::expression_context::ExpressionContext;

/// Value picked by the first of its cases that holds.
#[derive(Clone, Debug, PartialEq)]
pub struct Select<T> {
  pub cases: Vec<SelectCase<T>>,
}

impl<T> Select<T> {
  /// Returns the value of the first case that holds, or `None` when none does.
  pub fn pick(&self, context: &ExpressionContext<'_>) -> Option<&T> {
    self
      .cases
      .iter()
      .find(|case| case.condition.as_ref().is_none_or(|condition| condition.holds(context)))
      .map(|case| &case.value)
  }
}
