use serde::{Serialize, Serializer};
use xrf_collections::{BTreeMap, BTreeSet};
use xrf_game_definition::{DefinitionChoice, DefinitionLoader, DefinitionPart, DefinitionTable};
use xrf_game_expression::{Condition, ExpressionRole, ExpressionRoleEntity};
use xrf_game_facts::{FactDefinition, FactDefinitions};
use xrf_game_serialization::StateKeySpace;

use crate::event::declaration::declared_event::DeclaredEvent;
use crate::event::declaration::event_definition::EventDefinition;
use crate::event::declaration::event_id::EventId;
use crate::event::event_error::EventError;
use crate::event::script_event_kind::ScriptEventKind;
use crate::event::script_object_event::ScriptObjectEvent;
use crate::function::world::emit_event_action::EmitEventAction;
use crate::logic::logic_event::LogicEvent;

/// Events of a game by id and by name: its own, which code tells, and those its definitions declare. They are read once
/// at its start and never saved or digested.
#[derive(Clone, Debug)]
pub struct EventDefinitions {
  /// Events, in name order. None has a fingerprint: an event emitted before a save keeps the roles it was given, so
  /// nothing depends on a change of its roles.
  events: DefinitionTable<EventId, DeclaredEvent>,
  /// Every role that an event has.
  roles: Vec<ExpressionRole>,
}

impl Default for EventDefinitions {
  /// Creates the definitions of a game that has its own events alone.
  fn default() -> Self {
    Self::new(Self::list_native())
  }
}

impl EventDefinitions {
  /// Reads every event of `loader`, beside the game's own. Read them after `facts`, whose names no role can have.
  ///
  /// It is a failure to have a role that a condition cannot name, or that a line of `emit_event` cannot fill.
  pub fn read(loader: &mut DefinitionLoader, facts: &FactDefinitions) -> Self {
    let mut events: Vec<DeclaredEvent> = Self::list_native();

    for role in &Self::list_roles(&events) {
      loader.push_definition_failure::<FactDefinition>(
        role.get_name(),
        "has the name by which conditions name an entity of an event: name the fact otherwise",
      );
    }

    for (name, EventDefinition { roles }) in loader.read::<EventDefinition>() {
      // The loader refuses it at its end, as a name that the kind has built in.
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

  /// Returns the event `event`, or `None` for an id of other definitions.
  pub fn get(&self, event: EventId) -> Option<&DeclaredEvent> {
    self.events.get(event)
  }

  /// Returns the id of the event `name`.
  pub fn find(&self, name: &str) -> Option<EventId> {
    self.events.find(name)
  }

  /// Returns the event `name` with its declaration.
  ///
  /// # Errors
  ///
  /// Returns an error when neither the game nor a definition declares it.
  pub(crate) fn find_declared(&self, name: &str) -> Result<(EventId, &DeclaredEvent), EventError> {
    self
      .find(name)
      .and_then(|event| Some((event, self.get(event)?)))
      .ok_or_else(|| EventError::Undeclared {
        event: String::from(name),
        closest: self.find_closest(name).map(String::from),
      })
  }

  /// Returns the declared name closest to the misspelt `name`, if any is close.
  pub fn find_closest(&self, name: &str) -> Option<&str> {
    self.events.find_closest(name)
  }

  /// Returns every event by its id, in name order.
  pub fn iter(&self) -> impl Iterator<Item = (EventId, &DeclaredEvent)> {
    self.events.iter()
  }

  /// Returns the key space by which a save names events.
  pub fn get_key_space(&self) -> &dyn StateKeySpace {
    &self.events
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

    event
      .ensure_roles(emitted.roles.0.keys())
      .err()
      .map(|error| error.to_string())
  }

  fn new(events: Vec<DeclaredEvent>) -> Self {
    let roles: BTreeSet<ExpressionRole> = Self::list_roles(&events);
    let events: BTreeMap<String, DeclaredEvent> = events.into_iter().map(|event| (event.name.clone(), event)).collect();

    Self {
      events: events.into_iter().collect(),
      roles: roles.into_iter().collect(),
    }
  }

  /// Returns the game's own events, which code tells.
  fn list_native() -> Vec<DeclaredEvent> {
    ScriptEventKind::LIST
      .into_iter()
      .map(|kind| DeclaredEvent {
        name: String::from(kind.get_name()),
        roles: kind
          .get_role_names()
          .iter()
          .map(|name| ExpressionRole::new(name))
          .collect(),
        native: Some(kind),
      })
      .collect()
  }

  /// Returns every role that one of `events` has.
  fn list_roles(events: &[DeclaredEvent]) -> BTreeSet<ExpressionRole> {
    events.iter().flat_map(|event| event.roles.iter().cloned()).collect()
  }

  /// Returns the reason a condition cannot name, or the action `emit_event` cannot fill, every one of `roles`, if any.
  fn find_role_problem(roles: &[String], facts: &FactDefinitions) -> Option<String> {
    roles.iter().enumerate().find_map(|(place, role)| {
      if !Condition::is_fact_name(role) || role.contains('.') {
        Some(format!("'{role}' is no name by which a condition can tell an entity"))
      } else if facts.find(role).is_some() {
        Some(format!("'{role}' is the name of a fact: name the role otherwise"))
      } else if EmitEventAction::describe()
        .fields
        .iter()
        .any(|field| field.name == role)
      {
        Some(format!(
          "'{role}' is the name of an argument of the action 'emit_event': name the role otherwise"
        ))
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
    serializer.collect_map(self.events.iter().map(|(_, event)| {
      let roles: Vec<&str> = event.roles.iter().map(ExpressionRole::get_name).collect();

      (&event.name, roles)
    }))
  }
}
