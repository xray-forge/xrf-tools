use xrf_collections::{BTreeMap, BTreeSet};
use xrf_game_definition::DefinitionLoader;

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
  /// Warns of each event that no action emits, each that nothing waits for, and each field that what waits for it reads
  /// and no action fills. Skipped after a failure, as what was refused may be what does.
  pub fn check(&self, loader: &mut DefinitionLoader) {
    if loader.has_failures() {
      return;
    }

    let emitted: BTreeMap<&str, BTreeSet<&str>> = self.logic.list_emitted();

    for (id, event) in self.events.iter().filter(|(_, event)| event.native.is_none()) {
      let filled: Option<&BTreeSet<&str>> = emitted.get(event.name.as_str());

      if filled.is_none() {
        loader.push_warning::<EventDefinition>(
          &event.name,
          "is never emitted, unless a script does: no action 'emit_event' names it",
        );
      }

      if !self.logic.waits_for(id) {
        loader.push_warning::<EventDefinition>(
          &event.name,
          "wakes nothing, unless a script handles it: no rule or state machine waits for it",
        );
      }

      for (field, listener) in filled
        .map(|filled| self.list_unfilled(id, event, filled))
        .unwrap_or_default()
      {
        loader.push_warning::<EventDefinition>(
          &event.name,
          format!(
            "is never emitted with the field '{field}', which {listener} asks for: give it in the action 'emit_event'"
          ),
        );
      }
    }
  }

  /// Returns the fields of `event` that are not among `filled`, each with a rule or a state machine that asks for it.
  fn list_unfilled<'e>(
    &self,
    id: EventId,
    event: &'e DeclaredEvent,
    filled: &BTreeSet<&str>,
  ) -> Vec<(&'e str, String)> {
    event
      .fields
      .iter()
      .map(|field| &*field.name)
      .filter(|field| !filled.contains(field))
      .filter_map(|field| Some((field, self.logic.find_listener(id, field)?)))
      .collect()
  }
}
