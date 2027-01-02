use crate::names::expression_argument_error::ExpressionArgumentError;
use crate::names::expression_function::ExpressionFunction;
use crate::names::expression_scope::ExpressionScope;
use crate::values::expression_call::ExpressionCall;

/// Functions conditions may call.
pub trait ExpressionFunctions {
  /// Returns the function `name`.
  ///
  /// # Errors
  ///
  /// Returns the reason a condition cannot call it.
  fn find(&self, name: &str) -> Result<ExpressionFunction, String>;

  /// Binds the function `name` to `arguments`, those after its object, which may read the parameters of `scope`.
  ///
  /// # Errors
  ///
  /// Returns the reason for each argument the function does not take.
  fn bind(
    &self,
    name: &str,
    arguments: &[&str],
    scope: ExpressionScope<'_>,
  ) -> Result<ExpressionCall, Vec<ExpressionArgumentError>>;
}
