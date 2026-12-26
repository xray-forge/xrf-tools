use std::any::Any;
use std::sync::Arc;

use xrf_error::XrfResult;

/// Shared resources loaded from files, which a save names by key and a load finds again, such as a body model by its
/// visual.
pub trait StateResources {
  /// Returns the resource of `kind` named `key`, of the type that `kind` stands for.
  ///
  /// # Errors
  ///
  /// Returns an error when no resource of `kind` has that key or it does not read.
  fn find(&mut self, kind: &'static str, key: &str) -> XrfResult<Arc<dyn Any + Send + Sync>>;
}
