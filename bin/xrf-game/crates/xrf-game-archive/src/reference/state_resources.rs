use std::any::Any;
use std::sync::Arc;

use xrf_error::XrfResult;

/// Shared resources a save names by key and a load finds again, as a creature body's hitbox set by its visual: what
/// state holds read from files, never written into a save.
pub trait StateResources {
  /// Returns the resource of `kind` named `key`, its type the one `kind` names.
  ///
  /// # Errors
  ///
  /// When no resource of `kind` has that key or it does not read.
  fn find(&mut self, kind: &'static str, key: &str) -> XrfResult<Arc<dyn Any + Send + Sync>>;
}
