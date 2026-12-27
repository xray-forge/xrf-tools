use serde::{Serialize, Serializer};
use xrf_collections::BTreeSet;
use xrf_game_definition::DefinitionLoader;
use xrf_game_expression::{Condition, ExpressionRole, ExpressionRoleEntity};
use xrf_game_facts::{FactDefinition, FactDefinitions};
use xrf_game_serialization::StateKeySpace;
use xrf_text::EditDistance;

use crate::event::declaration::declared_event::DeclaredEvent;
use crate::event::declaration::event_definition::EventDefinition;
use crate::event::declaration::event_id::EventId;
use crate::event::script_event_kind::ScriptEventKind;
use crate::event::script_object_event::ScriptObjectEvent;
use crate::function::action::game_action_call::GameActionCall;
use crate::function::world::emit_event_action::EmitEventAction;
use crate::logic::logic_event::LogicEvent;
use crate::logic::rule::rule_definitions::RuleDefinitions;
use crate::logic::state_machine::declared::state_machine_definitions::StateMachineDefinitions;

/// Events of a game by id and by name: its own, which code tells, and those its definitions declare. They are read once
/// at its start and never saved or digested.
#[derive(Clone, Debug)]
pub struct EventDefinitions {
  /// Events sorted by name. The index of one is its id.
  events: Vec<DeclaredEvent>,
  /// Every role that an event has.
  roles: Vec<ExpressionRole>,
}

impl Default for EventDefinitions {
  /// Creates the definitions of a game that has its own events alone.
  fn default() -> Self {
    let native = ScriptEventKind::LIST.into_iter().map(|kind| DeclaredEvent {
      name: String::from(kind.get_name()),
      roles: kind
        .get_role_names()
        .iter()
        .map(|name| ExpressionRole::new(name))
        .collect(),
      native: Some(kind),
    });

    Self::new(native.collect())
  }
}

impl EventDefinitions {
  /// Reads every event of `loader`, beside the game's own. Read them after `facts`, whose names no role can have.
  ///
  /// It is a failure to have the name of one of the game's own events, or a role that a condition cannot name.
  pub fn read(loader: &mut DefinitionLoader, facts: &FactDefinitions) -> Self {
    let Self {
      mut events,
      roles: native_roles,
    } = Self::default();

    for event in &events {
      loader.declare_native::<EventDefinition>(&event.name);
    }

    for role in &native_roles {
      loader.push_definition_failure::<FactDefinition>(
        role.get_name(),
        "has the name by which conditions name an entity of an event: name the fact otherwise",
      );
    }

    for (name, EventDefinition { roles }) in loader.read::<EventDefinition>() {
      // Refused above, as the game declares it.
      if ScriptEventKind::LIST.iter().any(|kind| kind.get_name() == name) {
        continue;
      }

      match Self::find_role_problem(&roles, facts) {
        Some(problem) => loader.push_failure::<EventDefinition>(&name, "roles", problem),
        None => events.push(DeclaredEvent {
          name,
          roles: roles.iter().map(|role| ExpressionRole::new(role)).collect(),
          native: None,
        }),
      }
    }

    Self::new(events)
  }

  /// Warns of each declared event that no action of `rules` or `state_machines` emits, and each that nothing waits for.
  /// Skipped after a failure, as what was refused may be what does.
  pub fn check_used(
    &self,
    loader: &mut DefinitionLoader,
    rules: &RuleDefinitions,
    state_machines: &StateMachineDefinitions,
  ) {
    if loader.has_failures() {
      return;
    }

    let actions = rules
      .iter()
      .flat_map(|(_, rule)| &rule.actions)
      .chain(state_machines.iter().flat_map(|(_, it)| it.list_actions()));
    let emitted: BTreeSet<&str> = actions
      .filter_map(GameActionCall::get_emitted)
      .map(|emitted| emitted.event.get_name())
      .collect();

    for (id, event) in self.iter().filter(|(_, event)| event.native.is_none()) {
      if !emitted.contains(event.name.as_str()) {
        loader.push_warning::<EventDefinition>(&event.name, "is never emitted: no action 'emit_event' names it");
      }

      if !rules.waits_for(id) && !state_machines.waits_for(id) {
        loader.push_warning::<EventDefinition>(&event.name, "wakes nothing: no rule or state machine waits for it");
      }
    }
  }

  /// Returns the event `event`, or `None` for an id of other definitions.
  pub fn get(&self, event: EventId) -> Option<&DeclaredEvent> {
    self.events.get(event.get_index())
  }

  /// Returns the id of the event `name`.
  pub fn find(&self, name: &str) -> Option<EventId> {
    self.find_index(name).map(|index| EventId::new(index, name))
  }

  /// Returns the declared name closest to the misspelt `name`, if any is close.
  pub fn find_closest(&self, name: &str) -> Option<&str> {
    EditDistance::find_closest(name, self.events.iter().map(|event| event.name.as_str()))
  }

  /// Returns every event by its id, in name order.
  pub fn iter(&self) -> impl Iterator<Item = (EventId, &DeclaredEvent)> {
    self
      .events
      .iter()
      .zip(0..)
      .map(|(event, index)| (EventId::new(index, &event.name), event))
  }

  /// Returns every role that an event has, for the conditions that wait for one.
  pub(crate) fn get_roles(&self) -> &[ExpressionRole] {
    &self.roles
  }

  /// Returns `told` as rules and state machines hear it, or `None` when `is_heard` refuses its event.
  pub fn hear(&self, told: &ScriptObjectEvent, is_heard: impl Fn(EventId) -> bool) -> Option<LogicEvent> {
    let id: EventId = self
      .find(told.event.get_kind().get_name())
      .filter(|event| is_heard(*event))?;

    Some(LogicEvent {
      event: id,
      roles: self
        .get(id)?
        .roles
        .iter()
        .zip(told.get_entities())
        .filter_map(|(role, entity)| {
          Some(ExpressionRoleEntity {
            role: role.clone(),
            entity: entity?,
          })
        })
        .collect(),
    })
  }

  /// Returns the reason an action cannot emit what `emitted` says, if any. An undeclared event has none, as the
  /// reference to it is refused for that.
  pub(crate) fn find_emit_problem(&self, emitted: &EmitEventAction) -> Option<String> {
    let event: &DeclaredEvent = self.get(self.find(emitted.event.get_name())?)?;

    if event.native.is_some() {
      return Some(format!(
        "emits '{}', which the game alone tells: declare an event of your own as '[event.<name>]'",
        event.name
      ));
    }

    emitted
      .roles
      .0
      .keys()
      .find(|name| !event.roles.iter().any(|role| role.get_name() == name.as_str()))
      .map(|name| {
        format!(
          "names a role '{name}', which the event '{}' does not have: its roles are {}",
          event.name,
          event.describe_roles()
        )
      })
  }

  fn new(mut events: Vec<DeclaredEvent>) -> Self {
    events.sort_by(|left, right| left.name.cmp(&right.name));

    let roles: BTreeSet<ExpressionRole> = events.iter().flat_map(|event| event.roles.iter().cloned()).collect();

    Self {
      events,
      roles: roles.into_iter().collect(),
    }
  }

  /// Returns the reason a condition cannot name every one of `roles`, if any.
  fn find_role_problem(roles: &[String], facts: &FactDefinitions) -> Option<String> {
    roles.iter().enumerate().find_map(|(place, role)| {
      if !Condition::is_fact_name(role) || role.contains('.') {
        Some(format!("'{role}' is no name by which a condition can tell an entity"))
      } else if facts.find(role).is_some() {
        Some(format!("'{role}' is the name of a fact: name the role otherwise"))
      } else if roles[..place].contains(role) {
        Some(format!("names '{role}' twice"))
      } else {
        None
      }
    })
  }
}

impl Serialize for EventDefinitions {
  /// Writes the roles of each event under its name.
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_map(self.events.iter().map(|event| {
      let roles: Vec<&str> = event.roles.iter().map(ExpressionRole::get_name).collect();

      (&event.name, roles)
    }))
  }
}

impl StateKeySpace for EventDefinitions {
  fn get_space(&self) -> &'static str {
    EventId::SPACE
  }

  fn find_key(&self, index: u32) -> Option<&str> {
    self
      .events
      .get(usize::try_from(index).ok()?)
      .map(|event| event.name.as_str())
  }

  fn find_index(&self, key: &str) -> Option<u32> {
    self
      .events
      .binary_search_by(|event| event.name.as_str().cmp(key))
      .ok()
      .and_then(|index| u32::try_from(index).ok())
  }

  fn find_fingerprint(&self, _index: u32) -> Option<u64> {
    // An event emitted before the save keeps the roles it was given, so nothing depends on a change of its roles.
    None
  }

  fn get_count(&self) -> u32 {
    // Ids are `u32`, so a table never holds more entries.
    u32::try_from(self.events.len()).unwrap_or(u32::MAX)
  }
}
