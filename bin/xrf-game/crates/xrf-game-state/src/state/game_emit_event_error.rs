use std::fmt;

/// Reason an event is not emitted. A refused one wakes nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameEmitEventError {
  /// Neither the game nor a definition declares it.
  EventNotFound {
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
}

impl fmt::Display for GameEmitEventError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::EventNotFound { event, closest } => {
        write!(formatter, "there is no event '{event}'")?;

        match closest {
          Some(closest) => write!(formatter, "; did you mean '{closest}'?"),
          None => Ok(()),
        }
      }
      Self::ObjectNotFound { object } => write!(formatter, "object {object} is not in the game"),
      Self::RoleNotFound { event, role, roles } => {
        write!(
          formatter,
          "the event '{event}' has no role '{role}': its roles are {roles}"
        )
      }
      Self::NoListener { event } => write!(formatter, "no rule or state machine waits for '{event}'"),
    }
  }
}
