use xrf_collections::BTreeSet;
use xrf_game_expression::{Condition, ExpressionField};
use xrf_game_facts::FactDefinitions;

use crate::event::declaration::event_definitions::EventDefinitions;
use crate::function::action::game_action_call::GameActionCall;
use crate::function::action::game_action_requirement::GameActionRequirement;

/// Fields that the condition and the actions of a rule or a transition read, of the event it waits for or of its own
/// subject.
pub(crate) struct LogicFields<'c> {
  names: BTreeSet<&'c str>,
}

impl<'c> LogicFields<'c> {
  pub(crate) fn new(condition: Option<&'c Condition>, actions: &'c [GameActionCall]) -> Self {
    Self {
      names: condition
        .into_iter()
        .flat_map(Condition::list_fields)
        .chain(actions.iter().flat_map(GameActionCall::list_fields))
        .collect(),
    }
  }

  pub(crate) fn contains(&self, name: &str) -> bool {
    self.names.contains(name)
  }

  pub(crate) fn has_subject(&self) -> bool {
    self.contains(ExpressionField::SUBJECT)
  }

  /// Returns a warning for each of them that hides one of `facts`, which may be what was meant.
  pub(crate) fn list_hidden(&self, facts: &FactDefinitions) -> Vec<String> {
    self
      .names
      .iter()
      .filter(|name| facts.find(name).is_some())
      .map(|name| format!("reads '{name}' of the event, which hides the fact '{name}' here"))
      .collect()
  }

  /// Returns the reason one of `actions` cannot emit or cancel the event it does, if any.
  pub(crate) fn find_event_problem(actions: &[GameActionCall], events: &EventDefinitions) -> Option<String> {
    actions
      .iter()
      .filter_map(GameActionCall::get_requirement)
      .find_map(|requirement| match requirement {
        GameActionRequirement::Event(emitted) => events.find_emit_problem(emitted),
        GameActionRequirement::CancelledEvent(cancelled) => events.find_cancel_problem(cancelled),
        _ => None,
      })
  }
}
