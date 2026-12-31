use std::error::Error;
use std::fmt::{self, Display, Formatter};

/// Reason a state machine is not started or put in a state.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StateMachineError {
  /// No definition declares the state machine.
  Undeclared {
    state_machine: String,
    closest: Option<String>,
  },
  /// The state machine runs for a subject, and none is given.
  MissingSubject { state_machine: String },
  /// The state machine runs for no subject, and one is given.
  UnexpectedSubject { state_machine: String },
  /// The game has no object of the subject's raw id.
  SubjectNotFound { subject: u64 },
  /// The state machine has no such state.
  UnknownState {
    state_machine: String,
    state: String,
    /// Names of the states it has.
    states: Vec<String>,
  },
  /// The state machine runs, or is to start already.
  AlreadyRunning { state_machine: String },
}

impl Display for StateMachineError {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    match self {
      Self::Undeclared {
        state_machine,
        closest: None,
      } => write!(formatter, "no definition declares a state machine '{state_machine}'"),
      Self::Undeclared {
        state_machine,
        closest: Some(closest),
      } => write!(
        formatter,
        "no definition declares a state machine '{state_machine}'; did you mean '{closest}'?"
      ),
      Self::MissingSubject { state_machine } => write!(
        formatter,
        "state machine '{state_machine}' runs for a subject: give the id of the object"
      ),
      Self::UnexpectedSubject { state_machine } => {
        write!(formatter, "state machine '{state_machine}' runs for no subject")
      }
      Self::SubjectNotFound { subject } => write!(formatter, "the game has no object {subject}"),
      Self::UnknownState {
        state_machine,
        state,
        states,
      } => write!(
        formatter,
        "state machine '{state_machine}' has no state '{state}', only {}",
        states.join(", ")
      ),
      Self::AlreadyRunning { state_machine } => write!(formatter, "state machine '{state_machine}' runs already"),
    }
  }
}

impl Error for StateMachineError {}
