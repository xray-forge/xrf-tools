use xrf_collections::{BTreeMap, BTreeSet};
use xrf_game_expression::ExpressionRole;

use crate::event::declaration::event_id::EventId;
use crate::function::action::game_action_call::GameActionCall;
use crate::logic::condition::logic_roles::LogicRoles;
use crate::logic::rule::declared_rule::DeclaredRule;
use crate::logic::rule::rule_definitions::RuleDefinitions;
use crate::logic::state_machine::declared::state_machine_definitions::StateMachineDefinitions;

/// Rules and state machines of a game, which emit events and wait for them.
#[derive(Clone, Copy)]
pub struct LogicDefinitions<'d> {
  pub rules: &'d RuleDefinitions,
  pub state_machines: &'d StateMachineDefinitions,
}

impl<'d> LogicDefinitions<'d> {
  /// Returns whether a rule or a state machine waits for `event`.
  pub fn waits_for(self, event: EventId) -> bool {
    !self.rules.list_by_event(event).is_empty() || !self.state_machines.list_by_event(event).is_empty()
  }

  /// Returns the events that actions emit, with the roles that at least one action fills in each.
  pub(crate) fn list_emitted(self) -> BTreeMap<&'d str, BTreeSet<&'d str>> {
    let actions = self
      .rules
      .iter()
      .flat_map(|(_, rule)| &rule.actions)
      .chain(self.state_machines.iter().flat_map(|(_, it)| it.list_actions()));
    let mut emitted: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();

    for emit in actions.filter_map(GameActionCall::get_emitted) {
      emitted
        .entry(emit.event.get_name())
        .or_default()
        .extend(emit.roles.0.keys().map(String::as_str));
    }

    emitted
  }

  /// Returns the header of a rule or a state machine that waits for `event` and names its `role`, if any does. A state
  /// machine that runs for a subject hears of its own alone.
  pub(crate) fn find_listener(self, event: EventId, role: &ExpressionRole) -> Option<String> {
    let rule: Option<&DeclaredRule> = self
      .rules
      .list_by_event(event)
      .iter()
      .filter_map(|rule| self.rules.get(*rule))
      .find(|rule| LogicRoles::list_named(rule.condition.as_ref(), &rule.actions).contains(role));

    if let Some(rule) = rule {
      return Some(format!("[rule.{}]", rule.name));
    }

    self
      .state_machines
      .list_by_event(event)
      .iter()
      .filter_map(|transition| self.state_machines.find_transition(*transition))
      .filter_map(|(state_machine, transition)| Some((self.state_machines.get(state_machine)?, transition)))
      .find(|(state_machine, transition)| {
        (state_machine.has_subject && role.get_name() == ExpressionRole::SUBJECT)
          || LogicRoles::list_named(transition.condition.as_ref(), &transition.actions).contains(role)
      })
      .map(|(state_machine, _)| format!("[state_machine.{}]", state_machine.name))
  }
}
