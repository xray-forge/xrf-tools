use std::fmt;

use xrf_game_script::ScriptEventKind;

/// Reason an event is not emitted. A refused one wakes nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameEmitEventError {
  /// Object it would concern is not in the game.
  ObjectNotFound { object: u64 },
  /// Events of the kind concern nobody but their subject.
  NoOtherRole { event: ScriptEventKind },
  /// No rule and no transition of a state machine waits for it.
  NoListener { event: ScriptEventKind },
}

impl fmt::Display for GameEmitEventError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::ObjectNotFound { object } => write!(formatter, "object {object} is not in the game"),
      Self::NoOtherRole { event } => {
        write!(
          formatter,
          "an event '{}' concerns nobody but its subject",
          event.get_name()
        )
      }
      Self::NoListener { event } => {
        write!(formatter, "no rule or state machine waits for '{}'", event.get_name())
      }
    }
  }
}
