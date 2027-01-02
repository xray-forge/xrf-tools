use xrf_collections::BTreeSet;
use xrf_game_expression::{Condition, ExpressionObject};

use crate::event::declaration::event_definitions::EventDefinitions;
use crate::function::action::game_action_call::GameActionCall;
use crate::function::action::game_action_requirement::GameActionRequirement;

/// What the condition and the actions of a rule or a transition read of the event it waits for, and whether they name
/// what its state machine runs for.
pub(crate) struct LogicFields<'c> {
  names: BTreeSet<&'c str>,
  has_own_subject: bool,
}

impl<'c> LogicFields<'c> {
  pub(crate) fn new(condition: Option<&'c Condition>, actions: &'c [GameActionCall]) -> Self {
    Self {
      names: condition
        .into_iter()
        .flat_map(Condition::list_fields)
        .chain(actions.iter().flat_map(GameActionCall::list_fields))
        .collect(),
      has_own_subject: condition
        .into_iter()
        .flat_map(Condition::list_objects)
        .chain(actions.iter().flat_map(GameActionCall::list_objects))
        .any(|object| *object == ExpressionObject::Subject),
    }
  }

  /// Returns whether the field `name` of the event is read.
  pub(crate) fn contains(&self, name: &str) -> bool {
    self.names.contains(name)
  }

  /// Returns whether `param.subject` is named.
  pub(crate) fn has_own_subject(&self) -> bool {
    self.has_own_subject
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
