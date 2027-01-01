use std::sync::Arc;

use log::Level;

use crate::event::event_error::EventError;
use crate::function::action::game_action_error::GameActionError;
use crate::logic::logic_event::LogicEvent;
use crate::logic::rule::rule_definitions::RuleDefinitions;
use crate::logic::state_machine::declared::state_machine_definitions::StateMachineDefinitions;
use crate::logic::trace::logic_source::LogicSource;

/// Action of a rule or a state machine that was not done, as the log is told of it.
#[derive(Clone, Debug)]
pub(crate) struct LogicFailure {
  pub(crate) source: LogicSource,
  /// Fields of the action as written.
  pub(crate) text: Arc<str>,
  pub(crate) error: GameActionError,
}

impl LogicFailure {
  /// Returns whether a log that was told of `other` needs no word of this one: the same action failed, for whatever
  /// subject, or both lost an event, which is told once for all that emit.
  pub(crate) fn is_told_by(&self, other: &Self) -> bool {
    match (self.is_event_lost(), other.is_event_lost()) {
      (true, true) => true,
      (false, false) => self.text == other.text && self.source.is_of_same_definition(&other.source),
      _ => false,
    }
  }

  /// Returns the level it is logged at: a lost event is an error, as whatever waits for it never runs.
  pub(crate) fn get_level(&self) -> Level {
    if self.is_event_lost() {
      Level::Error
    } else {
      Level::Warn
    }
  }

  /// Returns the line that tells of it.
  pub(crate) fn describe(&self, rules: &RuleDefinitions, state_machines: &StateMachineDefinitions) -> String {
    let source: String = self.source.describe(rules, state_machines);

    if self.is_event_lost() {
      format!(
        "The world's logic emitted more than {} events in a tick, the most that wait for the next, and lost the rest, \
         such as one of {source}: rules or state machines emit what they run at. 'logic stats' lists those that run \
         most",
        LogicEvent::MAX_EMITTED
      )
    } else {
      format!("An action of {source} is not done, '{}': {}", self.text, self.error)
    }
  }

  fn is_event_lost(&self) -> bool {
    self.error == GameActionError::Event(EventError::TooMany)
  }
}
