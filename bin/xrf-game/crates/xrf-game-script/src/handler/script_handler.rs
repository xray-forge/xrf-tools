use std::fmt::{self, Debug, Display, Formatter};
use std::sync::Arc;

use crate::handler::handler_definition::HandlerOverride;
use crate::handler::handler_scope::HandlerScope;

/// Handler of an event, resolved at the game's start, with the name that tells it from every other.
pub(crate) struct ScriptHandler<H: ?Sized> {
  pub(crate) name: Arc<str>,
  /// Modules that made it: the one that defines it, then each that overrides it, in load order.
  pub(crate) modules: Vec<Arc<str>>,
  pub(crate) scope: HandlerScope,
  pub(crate) function: Arc<H>,
}

impl<H: ?Sized> ScriptHandler<H> {
  pub(crate) fn new(name: &str, module: &Arc<str>, scope: HandlerScope, function: &Arc<H>) -> Self {
    Self {
      name: Arc::from(name),
      modules: vec![Arc::clone(module)],
      scope,
      function: Arc::clone(function),
    }
  }

  /// Puts what `make` of `module` returns for its function in the function's place.
  pub(crate) fn override_with(&mut self, module: &Arc<str>, make: &HandlerOverride<H>) {
    self.function = make(Arc::clone(&self.function));
    self.modules.push(Arc::clone(module));
  }
}

impl<H: ?Sized> Clone for ScriptHandler<H> {
  /// Shares the function, so `H` need not be `Clone`.
  fn clone(&self) -> Self {
    Self {
      name: Arc::clone(&self.name),
      modules: self.modules.clone(),
      scope: self.scope,
      function: Arc::clone(&self.function),
    }
  }
}

impl<H: ?Sized> Display for ScriptHandler<H> {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    write!(
      formatter,
      "Handler '{}' of '{}'",
      self.name,
      self.modules.join("', overridden by '")
    )
  }
}

impl<H: ?Sized> Debug for ScriptHandler<H> {
  /// Formats the name, the modules and the scope, without the function.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("ScriptHandler")
      .field("name", &self.name)
      .field("modules", &self.modules)
      .field("scope", &self.scope)
      .finish_non_exhaustive()
  }
}
