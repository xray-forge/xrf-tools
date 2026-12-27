use xrf_collections::BTreeSet;
use xrf_game_expression::{Condition, ExpressionCall};

use crate::function::expression::game_function_call::GameFunctionCall;
use crate::function::world::in_state_condition::InStateCondition;

/// What a condition reads that tells of its changes, so the condition is judged again only then.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ConditionReads {
  /// Numbers of facts.
  pub facts: BTreeSet<u32>,
  /// Names of state machines whose state it asks for.
  pub state_machines: BTreeSet<String>,
}

impl ConditionReads {
  /// Returns what `condition` reads.
  pub fn of(condition: &Condition) -> Self {
    Self {
      facts: condition.list_facts(),
      state_machines: Self::list_states(condition)
        .map(|state| String::from(state.state_machine.get_name()))
        .collect(),
    }
  }

  /// Returns the states of state machines that `condition` asks for.
  pub(crate) fn list_states(condition: &Condition) -> impl Iterator<Item = &InStateCondition> {
    condition
      .list_calls()
      .filter_map(ExpressionCall::get::<GameFunctionCall>)
      .filter_map(GameFunctionCall::get_state)
  }

  pub fn is_empty(&self) -> bool {
    self.facts.is_empty() && self.state_machines.is_empty()
  }
}
