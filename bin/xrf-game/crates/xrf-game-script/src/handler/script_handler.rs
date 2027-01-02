use std::fmt::{self, Debug, Display, Formatter};
use std::sync::Arc;

use crate::handler::handler_definition::HandlerOverride;
use crate::handler::handler_id::HandlerId;
use crate::handler::handler_scope::HandlerScope;
use crate::handler::handler_target::HandlerTarget;

/// Handler of an event, resolved at the game's start.
pub(crate) struct ScriptHandler<H: ?Sized> {
  pub(crate) id: HandlerId,
  /// Modules that made it: the one that defines it, then each that overrides it, in load order.
  pub(crate) modules: Vec<Arc<str>>,
  pub(crate) scope: HandlerScope,
  pub(crate) function: Arc<H>,
}

impl<H: ?Sized> ScriptHandler<H> {
  pub(crate) fn new(id: HandlerId, module: &Arc<str>, scope: HandlerScope, function: &Arc<H>) -> Self {
    Self {
      id,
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

  /// Returns whether it is the one that `target` names.
  pub(crate) fn is_target(&self, target: &HandlerTarget) -> bool {
    match (&self.id, target) {
      (HandlerId::Name(name), HandlerTarget::Name(target)) => **name == **target,
      (
        HandlerId::Unnamed { module, event, .. },
        HandlerTarget::Unnamed {
          module: target_module,
          event: target_event,
        },
      ) => **module == **target_module && **event == **target_event,
      _ => false,
    }
  }
}

impl<H: ?Sized> Clone for ScriptHandler<H> {
  /// Shares the function, so `H` need not be `Clone`.
  fn clone(&self) -> Self {
    Self {
      id: self.id.clone(),
      modules: self.modules.clone(),
      scope: self.scope,
      function: Arc::clone(&self.function),
    }
  }
}

impl<H: ?Sized> Display for ScriptHandler<H> {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    match &self.id {
      HandlerId::Name(name) => write!(formatter, "Handler '{name}'")?,
      HandlerId::Unnamed { event, .. } => write!(formatter, "Handler of '{event}'")?,
    }

    write!(formatter, " of '{}'", self.modules.join("', overridden by '"))
  }
}

impl<H: ?Sized> Debug for ScriptHandler<H> {
  /// Formats the id, the modules and the scope, without the function.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("ScriptHandler")
      .field("id", &self.id)
      .field("modules", &self.modules)
      .field("scope", &self.scope)
      .finish_non_exhaustive()
  }
}
