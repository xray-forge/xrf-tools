use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use crate::binder::binder_update::BinderUpdate;
use crate::handler::before_hit_handler::BeforeHitHandler;
use crate::handler::event_handler::EventHandler;
use crate::handler::handler_definition::{HandlerDefinition, HandlerOverride};
use crate::handler::handler_scope::HandlerScope;

/// What the scripts of one mod, or of the game itself, define: handlers of events by name, and binder classes.
///
/// The game resolves its modules once at start, in load order. The functions are Rust closures until a script runtime
/// loads scripts.
#[derive(Clone)]
pub struct ScriptModule {
  pub(crate) name: Arc<str>,
  /// Handlers and overrides by name, in the order added.
  pub(crate) handlers: Vec<(String, HandlerDefinition)>,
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

  /// Adds the handler `name`, called after each event named `event` on any object.
  pub fn add_handler(&mut self, name: &str, event: &str, function: Arc<EventHandler>) {
    self.push(
      name,
      HandlerDefinition::Event(HandlerScope::Global, String::from(event), function),
    );
  }

  /// Adds the handler `name`, called after each event named `event` on the objects that scripts subscribe to it
  /// ([`subscribe`](crate::GameObjectApi::subscribe)).
  pub fn add_object_handler(&mut self, name: &str, event: &str, function: Arc<EventHandler>) {
    self.push(
      name,
      HandlerDefinition::Event(HandlerScope::Object, String::from(event), function),
    );
  }

  /// Adds the handler `name`, called before any creature takes a hit.
  pub fn add_before_hit_handler(&mut self, name: &str, function: Arc<BeforeHitHandler>) {
    self.push(name, HandlerDefinition::BeforeHit(HandlerScope::Global, function));
  }

  /// Adds the handler `name`, called before a hit on the creatures that scripts subscribe to it
  /// ([`subscribe`](crate::GameObjectApi::subscribe)).
  pub fn add_object_before_hit_handler(&mut self, name: &str, function: Arc<BeforeHitHandler>) {
    self.push(name, HandlerDefinition::BeforeHit(HandlerScope::Object, function));
  }

  /// Puts what `make` returns for the event handler `name`, defined before, in its place.
  pub fn override_handler(&mut self, name: &str, make: Arc<HandlerOverride<EventHandler>>) {
    self.push(name, HandlerDefinition::OverrideEvent(make));
  }

  /// Puts what `make` returns for the before-hit handler `name`, defined before, in its place.
  pub fn override_before_hit_handler(&mut self, name: &str, make: Arc<HandlerOverride<BeforeHitHandler>>) {
    self.push(name, HandlerDefinition::OverrideBeforeHit(make));
  }

  /// Adds the binder class `class`, whose `update` runs each tick for every online object bound to it.
  pub fn add_binder(&mut self, class: &str, update: Arc<BinderUpdate>) {
    self.binders.push((String::from(class), update));
  }

  fn push(&mut self, name: &str, definition: HandlerDefinition) {
    self.handlers.push((String::from(name), definition));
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
        &self.handlers.iter().map(|(name, _)| name).collect::<Vec<&String>>(),
      )
      .field(
        "binders",
        &self.binders.iter().map(|(class, _)| class).collect::<Vec<&String>>(),
      )
      .finish()
  }
}
