use std::sync::Arc;

use crate::handler::before_hit_handler::BeforeHitHandler;
use crate::handler::event_handler::EventHandler;
use crate::handler::handler_scope::HandlerScope;

/// Makes a handler from the one it overrides, which it may call.
pub type HandlerOverride<H> = dyn Fn(Arc<H>) -> Arc<H> + Send + Sync;

/// What a script module declares under the name of a handler.
#[derive(Clone)]
pub(crate) enum HandlerDefinition {
  BeforeHit(HandlerScope, Arc<BeforeHitHandler>),
  /// Handler of the event of that name.
  Event(HandlerScope, String, Arc<EventHandler>),
  /// Override of a before-hit handler defined before.
  OverrideBeforeHit(Arc<HandlerOverride<BeforeHitHandler>>),
  /// Override of an event handler defined before, for the same event.
  OverrideEvent(Arc<HandlerOverride<EventHandler>>),
}
