use xrf_collections::BTreeSet;
use xrf_game_expression::{Condition, ConditionCall, ExpressionObject};

use crate::function::expression::game_function_call::GameFunctionCall;
use crate::function::expression::game_function_read::GameFunctionRead;
use crate::function::world::has_ended_condition::HasEndedCondition;
use crate::logic::condition::state_read::StateRead;
use crate::logic::wake::world_read::WorldRead;

/// Parts of the world that a condition reads.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ConditionReads {
  /// Reads that tell of their changes, so the condition is evaluated again only then.
  pub tracked: BTreeSet<WorldRead>,
  /// Those of `tracked` that it asks of its subject and of nobody else, so a change that concerns another leaves its
  /// answer as it was.
  pub of_subject: BTreeSet<WorldRead>,
  /// Functions, and objects named and compared, that nothing tells to have changed.
  pub untracked: BTreeSet<String>,
}

impl ConditionReads {
  /// Returns what `condition` reads.
  pub fn of(condition: &Condition) -> Self {
    let mut reads: Self = Self {
      tracked: condition.list_facts().into_iter().map(WorldRead::Fact).collect(),
      untracked: condition
        .list_compared_names()
        .into_iter()
        .map(|name| format!("object.{name}"))
        .collect(),
      ..Self::default()
    };
    let mut of_others: BTreeSet<WorldRead> = BTreeSet::new();

    for (call, object) in Self::list_calls(condition) {
      match call.get_read() {
        GameFunctionRead::Tracked(read) => {
          reads.tracked.insert(read.clone());

          if object.is_some_and(ExpressionObject::is_subject) {
            reads.of_subject.insert(read.clone());
          } else {
            of_others.insert(read.clone());
          }
        }
        GameFunctionRead::Constant => {}
        GameFunctionRead::Untracked => {
          reads.untracked.insert(String::from(call.get_name()));
        }
      }
    }

    reads.of_subject.retain(|read| !of_others.contains(read));

    reads
  }

  /// Returns the states of state machines that `condition` asks for.
  pub(crate) fn list_states(condition: &Condition) -> impl Iterator<Item = StateRead<'_>> {
    condition.list_calls().filter_map(|ConditionCall { call, object }| {
      Some(StateRead {
        condition: call.get::<GameFunctionCall>()?.get_function()?,
        has_subject: object.is_some(),
      })
    })
  }

  /// Returns the names of the quests of which `condition` asks whether they ended.
  pub(crate) fn list_ended(condition: &Condition) -> impl Iterator<Item = &str> {
    Self::list_calls(condition).filter_map(|(call, _)| Some(call.get_function::<HasEndedCondition>()?.quest.get_name()))
  }

  /// Returns the names of the state machines whose state `condition` asks for.
  pub(crate) fn list_state_machines(condition: &Condition) -> impl Iterator<Item = &str> {
    Self::list_calls(condition).filter_map(|(call, _)| match call.get_read() {
      GameFunctionRead::Tracked(WorldRead::StateMachine(name)) => Some(&**name),
      _ => None,
    })
  }

  /// Returns what nothing tells to have changed, quoted: `'health'`. `None` without any.
  pub(crate) fn describe_untracked(&self) -> Option<String> {
    if self.untracked.is_empty() {
      return None;
    }

    let names: Vec<String> = self.untracked.iter().map(|name| format!("'{name}'")).collect();

    Some(names.join(" or "))
  }

  /// Returns the functions that `condition` calls, each with the object it is asked of.
  fn list_calls(condition: &Condition) -> impl Iterator<Item = (&GameFunctionCall, Option<&ExpressionObject>)> {
    condition
      .list_calls()
      .filter_map(|ConditionCall { call, object }| Some((call.get::<GameFunctionCall>()?, object)))
  }
}
