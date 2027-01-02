use xrf_collections::HashMap;
use xrf_error::XrfError;

use crate::handler::handler_answer::HandlerAnswer;
use crate::handler::handler_id::HandlerId;
use crate::handler::handler_stats::HandlerStats;
use crate::handler::script_handler::ScriptHandler;

/// Record of the calls of a game's handlers since its start or load, for tools alone: it is neither saved nor digested,
/// and nothing in play reads it.
#[derive(Clone, Debug, Default)]
pub struct HandlerTrace {
  handlers: HashMap<HandlerId, HandlerStats>,
}

impl HandlerTrace {
  /// Returns what became of the calls of the handler `id`.
  pub fn get(&self, id: &HandlerId) -> HandlerStats {
    self.handlers.get(id).cloned().unwrap_or_default()
  }

  /// Counts a call of `handler` that gave `answer`.
  pub(crate) fn push_answer<H: ?Sized>(&mut self, handler: &ScriptHandler<H>, answer: HandlerAnswer) {
    let stats: &mut HandlerStats = self.enter(handler);

    stats.called += 1;
    stats.refused += u64::from(answer == HandlerAnswer::Refuse);
  }

  /// Counts a call of `handler` that failed with `error`. The log is told of a handler's first failure alone, as it may
  /// fail on every tick.
  pub(crate) fn push_failure<H: ?Sized>(&mut self, handler: &ScriptHandler<H>, error: &XrfError) {
    let stats: &mut HandlerStats = self.enter(handler);

    if stats.failed == 0 {
      log::warn!("{handler} failed, and the log is not told if it does again: {error}");
    }

    stats.called += 1;
    stats.failed += 1;
    stats.last_error = Some(error.to_string());
  }

  fn enter<H: ?Sized>(&mut self, handler: &ScriptHandler<H>) -> &mut HandlerStats {
    self.handlers.entry(handler.id.clone()).or_default()
  }
}
