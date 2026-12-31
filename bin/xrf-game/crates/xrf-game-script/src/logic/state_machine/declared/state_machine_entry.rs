/// State machine that an action has enter a state, for checks and graphs.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StateMachineEntry {
  /// Name of the state machine.
  pub state_machine: String,
  /// State it enters; its initial one without one.
  pub state: Option<String>,
}
