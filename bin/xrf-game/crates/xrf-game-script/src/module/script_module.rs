use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use crate::binder::binder_update::BinderUpdate;
use crate::handler::before_hit_handler::BeforeHitHandler;
use crate::handler::event_handler::EventHandler;
use crate::handler::handler_definition::{HandlerDefinition, HandlerOverride};
use crate::handler::handler_scope::HandlerScope;
use crate::handler::handler_target::HandlerTarget;

/// What the scripts of one mod, or of the game itself, define: handlers of events, and binder classes.
///
/// The game resolves its modules once at start, in load order. The functions are Rust closures until a script runtime
/// loads scripts.
#[derive(Clone)]
pub struct ScriptModule {
  pub(crate) name: Arc<str>,
  /// Handlers and overrides, in the order added.
  pub(crate) handlers: Vec<HandlerDefinition>,
  /// Updates of binder classes by class name, in the order added.
  pub(crate) binders: Vec<(String, Arc<BinderUpdate>)>,
}

impl ScriptModule {
  /// Creates the module `name`, which defines nothing yet.
  pub fn new(name: &str) -> Self {
    Self {
      name: Arc::from(name),
      handlers: Vec::new(),
      binders: Vec::new(),
    }
  }

  /// Adds a handler called after each event named `event`. It needs a name of its own
  /// ([`add_named_handler`](Self::add_named_handler)) once the module has another of the event.
  pub fn add_handler(&mut self, event: &str, function: Arc<EventHandler>) {
    self.push_event(None, event, HandlerScope::Global, function);
  }

  /// Adds the handler `name`, called after each event named `event`.
  pub fn add_named_handler(&mut self, name: &str, event: &str, function: Arc<EventHandler>) {
    self.push_event(Some(name), event, HandlerScope::Global, function);
  }

  /// Adds the handler `name`, called after each event named `event` of the objects that scripts subscribe to it
  /// ([`subscribe`](crate::GameObjectApi::subscribe)): a volume for the creatures that cross its border, else the
  /// event's subject. Saves keep a subscription by the name.
  pub fn add_object_handler(&mut self, name: &str, event: &str, function: Arc<EventHandler>) {
    self.push_event(Some(name), event, HandlerScope::Object, function);
  }

  /// Adds a handler called before any creature takes a hit. It needs a name of its own
  /// ([`add_named_before_hit_handler`](Self::add_named_before_hit_handler)) once the module has another.
  pub fn add_before_hit_handler(&mut self, function: Arc<BeforeHitHandler>) {
    self.push_before_hit(None, HandlerScope::Global, function);
  }

  /// Adds the handler `name`, called before any creature takes a hit.
  pub fn add_named_before_hit_handler(&mut self, name: &str, function: Arc<BeforeHitHandler>) {
    self.push_before_hit(Some(name), HandlerScope::Global, function);
  }

  /// Adds the handler `name`, called before a hit on the creatures that scripts subscribe to it
  /// ([`subscribe`](crate::GameObjectApi::subscribe)).
  pub fn add_object_before_hit_handler(&mut self, name: &str, function: Arc<BeforeHitHandler>) {
    self.push_before_hit(Some(name), HandlerScope::Object, function);
  }

  /// Puts what `make` returns for the event handler `target`, defined before, in its place.
  pub fn override_handler(&mut self, target: impl Into<HandlerTarget>, make: Arc<HandlerOverride<EventHandler>>) {
    self
      .handlers
      .push(HandlerDefinition::OverrideEvent(target.into(), make));
  }

  /// Puts what `make` returns for the before-hit handler `target`, defined before, in its place.
  pub fn override_before_hit_handler(
    &mut self,
    target: impl Into<HandlerTarget>,
    make: Arc<HandlerOverride<BeforeHitHandler>>,
  ) {
    self
      .handlers
      .push(HandlerDefinition::OverrideBeforeHit(target.into(), make));
  }

  /// Adds the binder class `class`, whose `update` runs each tick for every online object bound to it.
  pub fn add_binder(&mut self, class: &str, update: Arc<BinderUpdate>) {
    self.binders.push((String::from(class), update));
  }

  fn push_event(&mut self, name: Option<&str>, event: &str, scope: HandlerScope, function: Arc<EventHandler>) {
    self.handlers.push(HandlerDefinition::Event {
      name: name.map(String::from),
      event: String::from(event),
      scope,
      function,
    });
  }

  fn push_before_hit(&mut self, name: Option<&str>, scope: HandlerScope, function: Arc<BeforeHitHandler>) {
    self.handlers.push(HandlerDefinition::BeforeHit {
      name: name.map(String::from),
      scope,
      function,
    });
  }
}

impl Debug for ScriptModule {
  /// Formats the names of the handlers and the binder classes, without the functions.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("ScriptModule")
      .field("name", &self.name)
      .field(
        "handlers",
        &self
          .handlers
          .iter()
          .map(HandlerDefinition::describe)
          .collect::<Vec<String>>(),
      )
      .field(
        "binders",
        &self.binders.iter().map(|(class, _)| class).collect::<Vec<&String>>(),
      )
      .finish()
  }
}
