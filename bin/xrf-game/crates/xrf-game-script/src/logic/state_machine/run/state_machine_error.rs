use std::error::Error;
use std::fmt::{self, Display, Formatter};

/// Reason a state machine cannot be put in a state.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StateMachineError {
  /// No definition declares the state machine.
  Undeclared {
    state_machine: String,
    closest: Option<String>,
  },
  /// The state machine has no such state.
  UnknownState {
    state_machine: String,
    state: String,
    /// Names of the states it has.
    states: Vec<String>,
  },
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
      Self::UnknownState {
        state_machine,
        state,
        states,
      } => write!(
        formatter,
        "state machine '{state_machine}' has no state '{state}', only {}",
        states.join(", ")
      ),
    }
  }
}

impl Error for StateMachineError {}
