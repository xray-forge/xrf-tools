use std::error::Error;
use std::fmt::{self, Display, Formatter};

/// Reason an event is not emitted. A refused one wakes nothing.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EventError {
  /// Neither the game nor a definition declares it.
  Undeclared {
    event: String,
    /// Declared name it may be a misspelling of.
    closest: Option<String>,
  },
  /// Object it would concern is not in the game.
  ObjectNotFound { object: u64 },
  /// The event has no such role; `roles` describes those it has.
  RoleNotFound { event: String, role: String, roles: String },
  /// No rule and no transition of a state machine waits for it.
  NoListener { event: String },
  /// The tick takes no more emitted events.
  TooMany,
}

impl Display for EventError {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    match self {
      Self::Undeclared { event, closest } => {
        write!(formatter, "there is no event '{event}'")?;

        match closest {
          Some(closest) => write!(formatter, "; did you mean '{closest}'?"),
          None => Ok(()),
        }
      }
      Self::ObjectNotFound { object } => write!(formatter, "the game has no object {object}"),
      Self::RoleNotFound { event, role, roles } => {
        write!(
          formatter,
          "the event '{event}' has no role '{role}': its roles are {roles}"
        )
      }
      Self::NoListener { event } => write!(formatter, "no rule or state machine waits for '{event}'"),
      Self::TooMany => write!(formatter, "too many events are emitted this tick"),
    }
  }
}

impl Error for EventError {}
