use crate::logic::rule::rule_id::RuleId;
use crate::logic::state_machine::declared::transition_id::TransitionId;

/// Identity of a rule or a transition, which a change wakes and whose condition is then evaluated.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum LogicId {
  Rule(RuleId),
  /// Transition of a state machine.
  Transition(TransitionId),
}
