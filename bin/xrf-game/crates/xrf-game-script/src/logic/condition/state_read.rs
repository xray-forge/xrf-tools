use crate::function::world::in_state_condition::InStateCondition;

/// State of a state machine that a condition asks for.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StateRead<'c> {
  pub(crate) condition: &'c InStateCondition,
  /// Whether it names the subject whose state it is.
  pub(crate) has_subject: bool,
}
