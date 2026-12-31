use crate::logic::state_machine::run::state_machine_request::StateMachineRequest;
use crate::logic::state_machine::run::woken_transition::WokenTransition;

/// Requests and woken transitions of one tick, fixed before anything runs.
pub(crate) struct StateMachineWakes {
  /// States to enter, asked for by actions or commands.
  pub(super) requests: Vec<StateMachineRequest>,
  /// Transitions that a condition or time woke. Those that wait for an event are found once the requests are entered,
  /// as a state machine hears the events of the tick it starts in.
  pub(super) transitions: Vec<WokenTransition>,
}
