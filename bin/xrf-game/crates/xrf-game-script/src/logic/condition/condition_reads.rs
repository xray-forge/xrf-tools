use xrf_collections::BTreeSet;
use xrf_game_expression::{Condition, ExpressionCall};

use crate::function::expression::game_function_call::GameFunctionCall;
use crate::function::expression::game_function_read::GameFunctionRead;
use crate::function::world::in_state_condition::InStateCondition;

/// What a condition reads that tells of its changes, so the condition is evaluated again only then.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ConditionReads {
  /// Numbers of facts.
  pub facts: BTreeSet<u32>,
  /// Names of state machines whose state it asks for.
  pub state_machines: BTreeSet<String>,
  /// Names of items it counts, in lowercase.
  pub items: BTreeSet<String>,
  /// Names of volumes it asks who is inside of, in lowercase.
  pub volumes: BTreeSet<String>,
}

impl ConditionReads {
  /// Returns what `condition` reads.
  pub fn of(condition: &Condition) -> Self {
    let mut reads: Self = Self {
      facts: condition.list_facts(),
      ..Self::default()
    };

    for read in Self::list_reads(condition) {
      match read {
        GameFunctionRead::State(state) => reads
          .state_machines
          .insert(String::from(state.state_machine.get_name())),
        GameFunctionRead::Items(item) => reads.items.insert(item.clone()),
        GameFunctionRead::Volume(volume) => reads.volumes.insert(volume.clone()),
      };
    }

    reads
  }

  /// Returns the states of state machines that `condition` asks for.
  pub(crate) fn list_states(condition: &Condition) -> impl Iterator<Item = &InStateCondition> {
    Self::list_reads(condition).filter_map(|read| match read {
      GameFunctionRead::State(state) => Some(state),
      GameFunctionRead::Items(_) | GameFunctionRead::Volume(_) => None,
    })
  }

  pub fn is_empty(&self) -> bool {
    let Self {
      facts,
      state_machines,
      items,
      volumes,
    } = self;

    facts.is_empty() && state_machines.is_empty() && items.is_empty() && volumes.is_empty()
  }

  fn list_reads(condition: &Condition) -> impl Iterator<Item = &GameFunctionRead> {
    condition
      .list_calls()
      .filter_map(ExpressionCall::get::<GameFunctionCall>)
      .filter_map(GameFunctionCall::get_read)
  }
}
