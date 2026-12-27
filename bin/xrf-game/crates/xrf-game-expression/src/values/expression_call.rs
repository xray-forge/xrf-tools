use std::any::Any;
use std::sync::Arc;

/// Function bound to the arguments of one call. Only the values of the game that bound it know its type.
#[derive(Clone, Debug)]
pub struct ExpressionCall {
  function: Arc<dyn Any + Send + Sync>,
}

impl ExpressionCall {
  pub fn new<F: Any + Send + Sync>(function: F) -> Self {
    Self {
      function: Arc::new(function),
    }
  }

  /// Returns the bound function, or `None` when it is no `F`.
  pub fn get<F: Any>(&self) -> Option<&F> {
    self.function.downcast_ref()
  }
}
