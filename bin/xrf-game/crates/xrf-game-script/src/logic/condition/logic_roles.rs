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
  /// Whether what is checked runs for a subject of its own, which it may name whatever it waits for.
  pub(crate) has_subject: bool,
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

    Self::list_named(condition, actions)
      .into_iter()
      .find(|role| !roles.contains(role) && !self.is_own_subject(role))
      .map(|role| {
        format!(
          "names '{}', which only what waits for {} has",
          role.get_name(),
          self.describe_events(role)
        )
      })
  }

  /// Returns the roles by which `condition` and `actions` name an entity.
  pub(crate) fn list_named<'c>(
    condition: Option<&'c Condition>,
    actions: &'c [GameActionCall],
  ) -> BTreeSet<&'c ExpressionRole> {
    condition
      .into_iter()
      .flat_map(Condition::list_roles)
      .chain(actions.iter().flat_map(GameActionCall::list_roles))
      .collect()
  }

  /// Returns whether `role` is the subject that what is checked runs for.
  pub(crate) fn is_own_subject(&self, role: &ExpressionRole) -> bool {
    self.has_subject && role.get_name() == ExpressionRole::SUBJECT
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
