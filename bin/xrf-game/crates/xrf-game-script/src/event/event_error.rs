use std::error::Error;
use std::fmt::{self, Display, Formatter};

use xrf_error::XrfError;
use xrf_game_expression::ExpressionType;

/// Reason an event is not emitted. A refused one wakes nothing.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EventError {
  /// Neither the game nor a definition declares it.
  Undeclared {
    event: String,
    /// Declared name it may be a misspelling of.
    closest: Option<String>,
  },
  /// The event has no such field; `fields` describes those it has.
  FieldNotFound {
    event: String,
    field: String,
    fields: String,
  },
  /// A field that always holds a value is left out, or its entity is gone.
  FieldMissing {
    event: String,
    field: String,
    r#type: ExpressionType,
  },
  /// The value is of another type than the field.
  FieldType {
    event: String,
    field: String,
    r#type: ExpressionType,
    given: ExpressionType,
  },
  /// The text is no value of the field's type.
  FieldValue {
    event: String,
    field: String,
    problem: String,
  },
  /// No rule, state machine or script handler waits for it. Handlers do not count for one of the game's own, which they
  /// hear from the game alone.
  NoListener { event: String, is_native: bool },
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
      Self::FieldNotFound { event, field, fields } => {
        write!(
          formatter,
          "the event '{event}' has no field '{field}': its fields are {fields}"
        )
      }
      Self::FieldMissing {
        event,
        field,
        r#type: ExpressionType::Entity,
      } => write!(
        formatter,
        "the event '{event}' needs its field '{field}', and no entity is given that is there"
      ),
      Self::FieldMissing { event, field, .. } => {
        write!(
          formatter,
          "the event '{event}' needs its field '{field}', which is left out"
        )
      }
      Self::FieldType {
        event,
        field,
        r#type,
        given,
      } => write!(
        formatter,
        "the field '{field}' of the event '{event}' takes a value of type '{}', not '{}'",
        r#type.get_name(),
        given.get_name()
      ),
      Self::FieldValue { event, field, problem } => {
        write!(formatter, "cannot give '{field}' of the event '{event}': {problem}")
      }
      Self::NoListener { event, is_native: true } => write!(
        formatter,
        "no rule or state machine waits for '{event}', and script handlers hear it only as the game tells it"
      ),
      Self::NoListener { event, .. } => {
        write!(
          formatter,
          "no rule, state machine or script handler waits for '{event}'"
        )
      }
      Self::TooMany => write!(formatter, "too many events are emitted this tick"),
    }
  }
}

impl Error for EventError {}

impl From<EventError> for XrfError {
  /// Lets a script's handler fail by an event it did not emit.
  fn from(error: EventError) -> Self {
    Self::invalid(error.to_string())
  }
}
