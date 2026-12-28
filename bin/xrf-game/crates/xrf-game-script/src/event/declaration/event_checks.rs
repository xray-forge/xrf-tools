use xrf_collections::{BTreeMap, BTreeSet};
use xrf_game_definition::DefinitionLoader;
use xrf_game_expression::ExpressionRole;

use crate::event::declaration::declared_event::DeclaredEvent;
use crate::event::declaration::event_definition::EventDefinition;
use crate::event::declaration::event_definitions::EventDefinitions;
use crate::event::declaration::event_id::EventId;
use crate::function::action::game_action_call::GameActionCall;
use crate::logic::condition::logic_roles::LogicRoles;
use crate::logic::rule::declared_rule::DeclaredRule;
use crate::logic::rule::rule_definitions::RuleDefinitions;
use crate::logic::state_machine::declared::state_machine_definitions::StateMachineDefinitions;

/// Checks of the declared events against the rules and state machines that emit them and wait for them.
pub struct EventChecks<'d> {
  pub events: &'d EventDefinitions,
  pub rules: &'d RuleDefinitions,
  pub state_machines: &'d StateMachineDefinitions,
}

impl EventChecks<'_> {
  /// Warns of each event that no action emits, each that nothing waits for, and each role that what waits for it names
  /// and no action fills. Skipped after a failure, as what was refused may be what does.
  pub fn check(&self, loader: &mut DefinitionLoader) {
    if loader.has_failures() {
      return;
    }

    let emitted: BTreeMap<&str, BTreeSet<&str>> = self.list_emitted();

    for (id, event) in self.events.iter().filter(|(_, event)| event.native.is_none()) {
      let filled: Option<&BTreeSet<&str>> = emitted.get(event.name.as_str());

      if filled.is_none() {
        loader.push_warning::<EventDefinition>(&event.name, "is never emitted: no action 'emit_event' names it");
      }

      if !self.rules.waits_for(id) && !self.state_machines.waits_for(id) {
        loader.push_warning::<EventDefinition>(&event.name, "wakes nothing: no rule or state machine waits for it");
      }

      for (role, listener) in filled
        .map(|filled| self.list_unfilled(id, event, filled))
        .unwrap_or_default()
      {
        let role: &str = role.get_name();

        loader.push_warning::<EventDefinition>(
          &event.name,
          format!(
            "is never emitted with the role '{role}', which {listener} asks for: write 'roles.{role}' in the action \
             'emit_event'"
          ),
        );
      }
    }
  }

  /// Returns the events that actions emit, with the roles that at least one action fills in each.
  fn list_emitted(&self) -> BTreeMap<&str, BTreeSet<&str>> {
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

  /// Returns the roles of `event` that are not among `filled`, each with a rule or a state machine that asks for it.
  fn list_unfilled<'e>(
    &self,
    id: EventId,
    event: &'e DeclaredEvent,
    filled: &BTreeSet<&str>,
  ) -> Vec<(&'e ExpressionRole, String)> {
    event
      .roles
      .iter()
      .filter(|role| !filled.contains(role.get_name()))
      .filter_map(|role| Some((role, self.find_listener(id, role)?)))
      .collect()
  }

  /// Returns the header of a rule or a state machine that waits for `event` and names its `role`, if any does. A state
  /// machine that runs for a subject hears of its own alone.
  fn find_listener(&self, event: EventId, role: &ExpressionRole) -> Option<String> {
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
