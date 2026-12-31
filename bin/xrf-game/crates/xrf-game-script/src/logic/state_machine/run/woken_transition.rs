use crate::logic::state_machine::declared::state_machine_definitions::StateMachineDefinitions;
use crate::logic::state_machine::run::state_machine_instance_id::StateMachineInstanceId;
use crate::logic::state_machine::run::transition_instance_id::TransitionInstanceId;
use crate::logic::wake::logic_wake::LogicWake;

/// Transition woken by the tick, before its condition is evaluated. Its state machine may be in another state.
pub(super) struct WokenTransition {
  pub(super) instance: StateMachineInstanceId,
  pub(super) id: TransitionInstanceId,
  pub(super) wake: LogicWake,
}

impl WokenTransition {
  /// Creates the transition `id` of `definitions`, woken by `wake`.
  pub(super) fn new(definitions: &StateMachineDefinitions, id: TransitionInstanceId, wake: LogicWake) -> Option<Self> {
    let (state_machine, _) = definitions.find_transition(id.transition)?;

    Some(Self {
      instance: id.get_instance(state_machine),
      id,
      wake,
    })
  }

  /// Returns whether one transition at most is taken of this one and `other`: one state machine's, woken by one event
  /// or both by none.
  pub(super) fn is_choice_with(&self, other: &Self) -> bool {
    self.instance == other.instance && self.wake.event == other.wake.event
  }
}
