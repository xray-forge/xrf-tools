use xrf_collections::BTreeSet;
use xrf_game_expression::{Condition, ConditionCall};

use crate::function::expression::game_function_call::GameFunctionCall;
use crate::function::expression::game_function_read::GameFunctionRead;
use crate::logic::condition::state_read::StateRead;
use crate::logic::wake::world_read::WorldRead;

/// Parts of the world that a condition reads.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ConditionReads {
  /// Reads that tell of their changes, so the condition is evaluated again only then.
  pub tracked: BTreeSet<WorldRead>,
  /// Names of the functions that nothing tells to have changed.
  pub untracked: BTreeSet<&'static str>,
}

impl ConditionReads {
  /// Returns what `condition` reads.
  pub fn of(condition: &Condition) -> Self {
    let mut reads: Self = Self {
      tracked: condition.list_facts().into_iter().map(WorldRead::Fact).collect(),
      untracked: BTreeSet::new(),
    };

    for call in Self::list_calls(condition) {
      match call.get_read() {
        GameFunctionRead::Tracked(read) => {
          reads.tracked.insert(read.clone());
        }
        GameFunctionRead::Constant => {}
        GameFunctionRead::Untracked => {
          reads.untracked.insert(call.get_name());
        }
      }
    }

    reads
  }

  /// Returns the states of state machines that `condition` asks for.
  pub(crate) fn list_states(condition: &Condition) -> impl Iterator<Item = StateRead<'_>> {
    condition.list_calls().filter_map(|ConditionCall { call, entity }| {
      Some(StateRead {
        condition: call.get::<GameFunctionCall>()?.get_function()?,
        has_subject: entity.is_some(),
      })
    })
  }

  /// Returns the functions that nothing tells to have changed, quoted: `'health'`. `None` without any.
  pub(crate) fn describe_untracked(&self) -> Option<String> {
    if self.untracked.is_empty() {
      return None;
    }

    let names: Vec<String> = self.untracked.iter().map(|name| format!("'{name}'")).collect();

    Some(names.join(" or "))
  }

  fn list_calls(condition: &Condition) -> impl Iterator<Item = &GameFunctionCall> {
    condition
      .list_calls()
      .filter_map(|ConditionCall { call, .. }| call.get::<GameFunctionCall>())
  }
}
