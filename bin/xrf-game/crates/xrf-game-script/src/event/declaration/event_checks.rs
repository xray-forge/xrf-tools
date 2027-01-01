use xrf_collections::{BTreeMap, BTreeSet};
use xrf_game_definition::DefinitionLoader;
use xrf_game_expression::ExpressionRole;

use crate::event::declaration::declared_event::DeclaredEvent;
use crate::event::declaration::event_definition::EventDefinition;
use crate::event::declaration::event_definitions::EventDefinitions;
use crate::event::declaration::event_id::EventId;
use crate::logic::logic_definitions::LogicDefinitions;

/// Checks of the declared events against the rules and state machines that emit them and wait for them.
pub struct EventChecks<'d> {
  pub events: &'d EventDefinitions,
  pub logic: LogicDefinitions<'d>,
}

impl EventChecks<'_> {
  /// Warns of each event that no action emits, each that nothing waits for, and each role that what waits for it names
  /// and no action fills. Skipped after a failure, as what was refused may be what does.
  pub fn check(&self, loader: &mut DefinitionLoader) {
    if loader.has_failures() {
      return;
    }

    let emitted: BTreeMap<&str, BTreeSet<&str>> = self.logic.list_emitted();

    for (id, event) in self.events.iter().filter(|(_, event)| event.native.is_none()) {
      let filled: Option<&BTreeSet<&str>> = emitted.get(event.name.as_str());

      if filled.is_none() {
        loader.push_warning::<EventDefinition>(&event.name, "is never emitted: no action 'emit_event' names it");
      }

      if !self.logic.waits_for(id) {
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
      .filter_map(|role| Some((role, self.logic.find_listener(id, role)?)))
      .collect()
  }
}
