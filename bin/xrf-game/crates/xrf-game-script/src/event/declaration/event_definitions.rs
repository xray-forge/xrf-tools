use std::sync::Arc;

use serde::{Serialize, Serializer};
use xrf_collections::BTreeMap;
use xrf_game_definition::{DefinitionChoice, DefinitionLoader, DefinitionPart, DefinitionTable};
use xrf_game_expression::{
  Condition, ExpressionEvents, ExpressionField, ExpressionFieldEntry, ExpressionFields, ExpressionType,
};
use xrf_game_objects::ObjectId;
use xrf_game_serialization::StateKeySpace;

use crate::event::declaration::declared_event::DeclaredEvent;
use crate::event::declaration::event_definition::EventDefinition;
use crate::event::declaration::event_field_type::EventFieldType;
use crate::event::declaration::event_id::EventId;
use crate::event::emitted_event::EmittedEvent;
use crate::event::event_error::EventError;
use crate::event::script_event::ScriptEvent;
use crate::event::script_event_kind::ScriptEventKind;
use crate::function::world::cancel_event_action::CancelEventAction;
use crate::function::world::emit_event_action::EmitEventAction;
use crate::logic::logic_event::LogicEvent;

/// Events of a game by id and by name: its own, which code tells, and those its definitions declare. They are read once
/// at its start and never saved or digested.
#[derive(Clone, Debug)]
pub struct EventDefinitions {
  /// Events, in name order. None has a fingerprint: what was emitted before a save is held to the declaration as it is
  /// told.
  events: DefinitionTable<EventId, DeclaredEvent>,
}

impl Default for EventDefinitions {
  /// Creates the definitions of a game that has its own events alone.
  fn default() -> Self {
    Self::new(Self::list_native())
  }
}

impl EventDefinitions {
  /// Reads every event of `loader`, beside the game's own.
  ///
  /// It is a failure to have a field that a condition cannot name, or that a line of `emit_event` cannot fill.
  pub fn read(loader: &mut DefinitionLoader) -> Self {
    let mut events: Vec<DeclaredEvent> = Self::list_native();

    for (name, EventDefinition { fields }) in loader.read::<EventDefinition>() {
      // The loader refuses it at its end, as a name that the kind has built in.
      if ScriptEventKind::LIST.iter().any(|kind| kind.get_name() == name) {
        continue;
      }

      let problem: Option<(String, String)> = fields
        .0
        .iter()
        .find_map(|(field, kind)| Some((format!("fields.{field}"), Self::find_field_problem(field, *kind)?)));

      if let Some((path, problem)) = problem {
        loader.push_failure::<EventDefinition>(&name, &path, problem);

        continue;
      }

      let mut fields: Vec<ExpressionField> = fields
        .0
        .iter()
        .map(|(field, EventFieldType { r#type, is_optional })| ExpressionField {
          name: Arc::from(field.as_str()),
          r#type: *r#type,
          is_optional: *is_optional,
        })
        .collect();

      fields.sort_by_key(|field| &*field.name != ExpressionField::SUBJECT);
      events.push(DeclaredEvent {
        name,
        fields,
        native: None,
      });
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

  /// Returns `told` as rules and state machines hear it, or `None` when `is_heard` refuses its event.
  pub fn hear(&self, told: &ScriptEvent, is_heard: impl Fn(EventId) -> bool) -> Option<LogicEvent> {
    let kind: ScriptEventKind = match told {
      ScriptEvent::Declared(event) => return is_heard(event.event).then(|| event.clone()),
      _ => told.get_kind()?,
    };
    let id: EventId = self.find(kind.get_name()).filter(|event| is_heard(*event))?;

    Some(LogicEvent {
      event: id,
      fields: self
        .get(id)?
        .fields
        .iter()
        .zip(told.list_values())
        .filter_map(|(field, value)| {
          Some(ExpressionFieldEntry {
            field: Arc::clone(&field.name),
            value: value?,
          })
        })
        .collect(),
    })
  }

  /// Returns `emitted` as it is told now, by what `is_there` says is in the game.
  ///
  /// # Errors
  ///
  /// Returns an error when an object it needs is gone, or the event was declared otherwise as it was emitted.
  pub fn deliver(&self, emitted: &EmittedEvent, is_there: impl Fn(ObjectId) -> bool) -> Result<LogicEvent, EventError> {
    let fields: ExpressionFields = match self.get(emitted.event) {
      Some(event) => event.check_fields(&emitted.fields, is_there)?,
      None => ExpressionFields::default(),
    };

    Ok(LogicEvent {
      event: emitted.event,
      fields,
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
      .ensure_given(emitted.fields.0.keys().map(String::as_str))
      .err()
      .map(|error| error.to_string())
  }

  /// Returns the reason an action cannot cancel what `cancelled` says, if any. An undeclared event has none, as the
  /// reference to it is refused for that.
  pub(crate) fn find_cancel_problem(&self, cancelled: &CancelEventAction) -> Option<String> {
    let event: &DeclaredEvent = self.get(self.find(cancelled.event.get_name())?)?;

    if event.native.is_some() {
      return Some(format!(
        "cancels '{}', which the game alone tells, as it happens",
        event.name
      ));
    }

    event
      .ensure_cancelled_by(cancelled.subject.is_some())
      .err()
      .map(|error| error.to_string())
  }

  fn new(events: Vec<DeclaredEvent>) -> Self {
    let events: BTreeMap<String, DeclaredEvent> = events.into_iter().map(|event| (event.name.clone(), event)).collect();

    Self {
      events: events.into_iter().collect(),
    }
  }

  /// Returns the game's own events, which code tells.
  fn list_native() -> Vec<DeclaredEvent> {
    ScriptEventKind::LIST
      .into_iter()
      .map(|kind| DeclaredEvent {
        name: String::from(kind.get_name()),
        fields: kind.list_fields().into_iter().map(|field| field.field).collect(),
        native: Some(kind),
      })
      .collect()
  }

  /// Returns the reason a condition cannot name, or the action `emit_event` cannot fill, the field `field` of the type
  /// `kind`, if any.
  fn find_field_problem(field: &str, kind: EventFieldType) -> Option<String> {
    if !Condition::is_fact_name(field) || field.contains('.') {
      return Some(String::from("is no name by which a condition can read a field"));
    }

    if field == ExpressionField::SUBJECT && kind.r#type != ExpressionType::Object {
      return Some(String::from("is whom or what the event is about, which is an 'object'"));
    }

    EmitEventAction::describe()
      .fields
      .iter()
      .any(|parameter| parameter.name == field)
      .then(|| String::from("is the name of an argument of the action 'emit_event': name the field otherwise"))
  }
}

impl ExpressionEvents for EventDefinitions {
  fn find_fields(&self, name: &str) -> Option<&[ExpressionField]> {
    self.get(self.find(name)?).map(|event| event.fields.as_slice())
  }

  fn list_with_field(&self, field: &str) -> Vec<&str> {
    self
      .iter()
      .filter(|(_, event)| event.find_field(field).is_some())
      .map(|(_, event)| event.name.as_str())
      .collect()
  }
}

impl Serialize for EventDefinitions {
  /// Writes the fields of each event under its name.
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_map(self.events.iter().map(|(_, event)| {
      let fields: BTreeMap<&str, EventFieldType> = event
        .fields
        .iter()
        .map(|field| {
          let kind: EventFieldType = EventFieldType {
            r#type: field.r#type,
            is_optional: field.is_optional,
          };

          (&*field.name, kind)
        })
        .collect();

      (&event.name, fields)
    }))
  }
}
