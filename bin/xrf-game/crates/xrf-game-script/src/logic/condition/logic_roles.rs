use xrf_collections::BTreeSet;
use xrf_game_definition::DefinitionReference;
use xrf_game_expression::{Condition, ExpressionRole};

use crate::event::declaration::declared_event::DeclaredEvent;
use crate::event::declaration::event_definition::EventKind;
use crate::event::declaration::event_definitions::EventDefinitions;
use crate::function::action::game_action_call::GameActionCall;

/// Check of the entities that a rule or a transition names, and of the events its actions emit.
pub(crate) struct LogicRoles<'e> {
  pub(crate) events: &'e EventDefinitions,
}

impl LogicRoles<'_> {
  /// Returns the reason `condition` or `actions` name an entity that `waited`, the event they run at, does not have, or
  /// that an action emits what it cannot, if they do.
  pub(crate) fn find_problem(
    &self,
    condition: Option<&Condition>,
    actions: &[GameActionCall],
    waited: Option<&DefinitionReference<EventKind>>,
  ) -> Option<String> {
    if let Some(problem) = actions
      .iter()
      .filter_map(GameActionCall::get_emitted)
      .find_map(|emitted| self.events.find_emit_problem(emitted))
    {
      return Some(problem);
    }

    let roles: &[ExpressionRole] = match waited {
      // Without a declaration nothing tells its roles, and the reference to it is refused.
      Some(waited) => &self.events.get(self.events.find(waited.get_name())?)?.roles,
      None => &[],
    };
    let named: BTreeSet<&ExpressionRole> = condition
      .into_iter()
      .flat_map(Condition::list_roles)
      .chain(actions.iter().flat_map(GameActionCall::list_roles))
      .collect();

    named.into_iter().find(|role| !roles.contains(role)).map(|role| {
      format!(
        "names '{}', which only what waits for {} has",
        role.get_name(),
        self.describe_events(role)
      )
    })
  }

  /// Returns the events that have an entity of `role`, quoted: `'hit' or 'death'`. `an event` for the subject, which
  /// all but a few have.
  fn describe_events(&self, role: &ExpressionRole) -> String {
    if role.get_name() == ExpressionRole::SUBJECT {
      return String::from("an event");
    }

    self
      .events
      .iter()
      .map(|(_, event)| event)
      .filter(|event: &&DeclaredEvent| event.roles.contains(role))
      .map(|event| format!("'{}'", event.name))
      .collect::<Vec<String>>()
      .join(" or ")
  }
}
