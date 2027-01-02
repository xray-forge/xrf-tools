use std::sync::Arc;

use xrf_collections::{HashMap, VecDeque};
use xrf_game_objects::ObjectLifecycle;

use crate::logic::trace::failed_condition::FailedCondition;
use crate::logic::trace::logic_failure::LogicFailure;
use crate::logic::trace::logic_firing::LogicFiring;
use crate::logic::trace::logic_id::LogicId;
use crate::logic::trace::logic_stats::LogicStats;
use crate::logic::trace::logic_trace_entry::LogicTraceEntry;

/// Record of a game's rules and state machines since its start or load, for tools alone: it is neither saved nor
/// digested, and nothing in play reads it.
#[derive(Clone, Debug, Default)]
pub struct LogicTrace {
  /// Latest runs, oldest first, at most [`Self::CAPACITY`].
  firings: VecDeque<LogicFiring>,
  /// Those that were woken.
  entries: HashMap<LogicId, LogicTraceEntry>,
  /// Actions that were not done, each once, as a rule may run on every tick.
  failures: Vec<LogicFailure>,
  /// How many of [`Self::failures`] the log was told of.
  told_failures: usize,
}

impl LogicTrace {
  pub const CAPACITY: usize = 256;

  /// Returns the firings kept, latest first.
  pub fn iter(&self) -> impl Iterator<Item = &LogicFiring> {
    self.firings.iter().rev()
  }

  /// Returns what became of `id`, or `None` for one that nothing has woken.
  pub fn get(&self, id: LogicId) -> Option<&LogicTraceEntry> {
    self.entries.get(&id)
  }

  /// Returns every rule and transition that was woken, with what became of it, in no order.
  pub fn iter_entries(&self) -> impl Iterator<Item = (LogicId, &LogicTraceEntry)> {
    self.entries.iter().map(|(id, entry)| (*id, entry))
  }

  /// Returns the counts of every rule and transition together.
  pub fn get_stats(&self) -> LogicStats {
    self.entries.values().map(|entry| entry.stats).sum()
  }

  /// Forgets the transitions of the subjects that `lifecycle` released. Their firings stay.
  pub fn forget(&mut self, lifecycle: &ObjectLifecycle) {
    if lifecycle.get_released().is_empty() {
      return;
    }

    self.entries.retain(|id, _| match id {
      LogicId::Rule(_) => true,
      LogicId::Transition(transition) => !transition.subject.is_some_and(|subject| lifecycle.is_released(subject)),
    });
  }

  /// Forgets the transitions of the quest of this `number`, which ended. Its firings stay.
  pub(crate) fn forget_quest(&mut self, number: u32) {
    self
      .entries
      .retain(|id, _| !matches!(id, LogicId::Transition(transition) if transition.number == Some(number)));
  }

  /// Counts that `id` was woken.
  pub(crate) fn wake(&mut self, id: LogicId) {
    self.entries.entry(id).or_default().stats.triggered += 1;
  }

  /// Keeps that `id` was evaluated and its condition did not hold, with `failed` if its terms were reported.
  pub(crate) fn fail(&mut self, id: LogicId, failed: FailedCondition) {
    let entry: &mut LogicTraceEntry = self.entries.entry(id).or_default();

    entry.stats.evaluated += 1;
    entry.failed = (!failed.terms.is_empty()).then_some(failed);
  }

  /// Counts that `id` was evaluated and its condition held, as it did when `id` last fired.
  pub(crate) fn keep(&mut self, id: LogicId) {
    let entry: &mut LogicTraceEntry = self.entries.entry(id).or_default();

    entry.stats.evaluated += 1;
    entry.failed = None;
  }

  /// Keeps that `id` was evaluated and ran as `firing` tells.
  pub(crate) fn fire(&mut self, id: LogicId, firing: LogicFiring) {
    let entry: &mut LogicTraceEntry = self.entries.entry(id).or_default();

    entry.stats.evaluated += 1;
    entry.stats.fired += 1;
    entry.last_fired = Some(firing.tick);
    entry.failed = None;
    self.push(firing);
  }

  /// Adds `firing`, dropping the oldest when full. Alone for a state entered on request, which nothing evaluates.
  pub(crate) fn push(&mut self, firing: LogicFiring) {
    for action in &firing.actions {
      let Some(error) = &action.error else {
        continue;
      };

      if !self
        .failures
        .iter()
        .any(|it| it.tells_of(&firing.source, &action.text, error))
      {
        self.failures.push(LogicFailure {
          source: firing.source.clone(),
          text: Arc::clone(&action.text),
          error: error.clone(),
        });
      }
    }

    if self.firings.len() == Self::CAPACITY {
      self.firings.pop_front();
    }

    self.firings.push_back(firing);
  }

  /// Returns the failures that the log was not told of yet, in the order in which they came.
  pub(crate) fn take_failures(&mut self) -> &[LogicFailure] {
    let told: usize = std::mem::replace(&mut self.told_failures, self.failures.len());

    self.failures.get(told..).unwrap_or_default()
  }
}
