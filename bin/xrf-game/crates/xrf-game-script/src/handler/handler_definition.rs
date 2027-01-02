use std::sync::Arc;

use crate::handler::before_hit_handler::BeforeHitHandler;
use crate::handler::event_handler::EventHandler;
use crate::handler::handler_scope::HandlerScope;
use crate::handler::handler_target::HandlerTarget;

/// Makes a handler from the one it overrides, which it may call.
pub type HandlerOverride<H> = dyn Fn(Arc<H>) -> Arc<H> + Send + Sync;

/// Handler or override that a script module declares.
#[derive(Clone)]
pub(crate) enum HandlerDefinition {
  BeforeHit {
    name: Option<String>,
    scope: HandlerScope,
    function: Arc<BeforeHitHandler>,
  },
  Event {
    name: Option<String>,
    event: String,
    scope: HandlerScope,
    function: Arc<EventHandler>,
  },
  /// Override of a before-hit handler defined before.
  OverrideBeforeHit(HandlerTarget, Arc<HandlerOverride<BeforeHitHandler>>),
  /// Override of an event handler defined before, for the same event.
  OverrideEvent(HandlerTarget, Arc<HandlerOverride<EventHandler>>),
}

impl HandlerDefinition {
  /// Describes the handler that it adds or overrides, for a person.
  pub(crate) fn describe(&self) -> String {
    match self {
      Self::BeforeHit { name: Some(name), .. } | Self::Event { name: Some(name), .. } => name.clone(),
      Self::BeforeHit { .. } => String::from("before hit"),
      Self::Event { event, .. } => event.clone(),
      Self::OverrideBeforeHit(target, _) | Self::OverrideEvent(target, _) => format!("override of {target}"),
    }
  }
}
