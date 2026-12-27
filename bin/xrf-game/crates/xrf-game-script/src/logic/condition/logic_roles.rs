use xrf_collections::BTreeSet;
use xrf_game_expression::{Condition, ExpressionRole};

use crate::event::script_event_kind::ScriptEventKind;
use crate::function::action::game_action_call::GameActionCall;

/// Check of the entities that a rule or a transition names.
pub(crate) struct LogicRoles;

impl LogicRoles {
  /// Returns the reason `condition` or `actions` name an entity that is not one of `roles`, if they do.
  pub(crate) fn find_problem(
    condition: Option<&Condition>,
    actions: &[GameActionCall],
    roles: &[ExpressionRole],
  ) -> Option<String> {
    let named: BTreeSet<ExpressionRole> = condition
      .into_iter()
      .flat_map(Condition::list_roles)
      .chain(actions.iter().filter_map(GameActionCall::get_role))
      .collect();

    named.into_iter().find(|role| !roles.contains(role)).map(|role| {
      format!(
        "names '{}', which only what waits for {} has",
        role.get_name(),
        Self::describe_events(role)
      )
    })
  }

  /// Returns the events that have an entity of `role`, quoted: `'hit' or 'death'`.
  fn describe_events(role: ExpressionRole) -> String {
    ScriptEventKind::LIST
      .into_iter()
      .filter(|event| event.get_roles().contains(&role))
      .map(|event| format!("'{}'", event.get_name()))
      .collect::<Vec<String>>()
      .join(" or ")
  }
}
