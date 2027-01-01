use std::sync::Arc;

use crate::event::script_event_kind::ScriptEventKind;
use crate::handler::handler_stage::HandlerStage;
use crate::handler::handler_stats::HandlerStats;

/// Plain description of a handler and of what became of its calls.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HandlerListing {
  pub event: ScriptEventKind,
  pub stage: HandlerStage,
  pub name: Arc<str>,
  /// Modules that made it: the one that defines it, then each that overrides it, in load order.
  pub modules: Vec<Arc<str>>,
  /// Number of objects subscribed to it, or `None` for one that is called for every object.
  pub subscribers: Option<usize>,
  pub stats: HandlerStats,
}
