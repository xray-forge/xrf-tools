use std::sync::Arc;

use xrf_game_expression::{ExpressionField, ExpressionFieldEntry, ExpressionFieldValue, ExpressionFields};
use xrf_game_objects::ObjectId;

use crate::event::event_error::EventError;
use crate::event::script_event_kind::ScriptEventKind;

/// Event that rules, state machines and script handlers can wait for.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeclaredEvent {
  pub name: String,
  /// What it tells, with whom or what it is about first.
  pub fields: Vec<ExpressionField>,
  /// Event of the game that tells it, or `None` for an event that actions and scripts emit.
  pub native: Option<ScriptEventKind>,
}

impl DeclaredEvent {
  /// Returns its field `name`.
  pub fn find_field(&self, name: &str) -> Option<&ExpressionField> {
    self.fields.iter().find(|field| &*field.name == name)
  }

  /// Returns `given` as the event tells it, without the optional entities that `is_there` says are gone.
  ///
  /// # Errors
  ///
  /// Returns an error for a field it does not have, a value of another type, and a required field that is left out or
  /// whose entity is gone.
  pub(crate) fn check_fields(
    &self,
    given: &ExpressionFields,
    is_there: impl Fn(ObjectId) -> bool,
  ) -> Result<ExpressionFields, EventError> {
    self.ensure_names(given.iter().map(|entry| &*entry.field))?;

    let mut fields: Vec<ExpressionFieldEntry> = Vec::with_capacity(self.fields.len());

    for field in &self.fields {
      let value: Option<&ExpressionFieldValue> = given.get(&field.name);

      if let Some(value) = value.filter(|value| value.get_type() != field.r#type) {
        return Err(EventError::FieldType {
          event: self.name.clone(),
          field: field.name.to_string(),
          r#type: field.r#type,
          given: value.get_type(),
        });
      }

      match value.filter(|value| !matches!(value, ExpressionFieldValue::Entity(entity) if !is_there(*entity))) {
        Some(value) => fields.push(ExpressionFieldEntry {
          field: Arc::clone(&field.name),
          value: value.clone(),
        }),
        None if field.is_optional => {}
        None => return Err(self.describe_missing(field)),
      }
    }

    Ok(fields.into_iter().collect())
  }

  /// Checks that an action that gives the fields `names` can emit it.
  ///
  /// # Errors
  ///
  /// Returns an error for a field it does not have, and for a required one that is not among them.
  pub(crate) fn ensure_given<'n>(&self, names: impl Iterator<Item = &'n str> + Clone) -> Result<(), EventError> {
    self.ensure_names(names.clone())?;

    match self
      .fields
      .iter()
      .find(|field| !field.is_optional && !names.clone().any(|name| name == &*field.name))
    {
      Some(field) => Err(self.describe_missing(field)),
      None => Ok(()),
    }
  }

  /// Checks that a subject, which `is_given` or not, tells which of its waiting events to cancel.
  ///
  /// # Errors
  ///
  /// Returns an error for a subject it does not have, and for one left out that it always has.
  pub(crate) fn ensure_cancelled_by(&self, is_given: bool) -> Result<(), EventError> {
    match self.find_field(ExpressionField::SUBJECT) {
      Some(subject) if !is_given && !subject.is_optional => Err(self.describe_missing(subject)),
      _ => self.ensure_names(is_given.then_some(ExpressionField::SUBJECT).into_iter()),
    }
  }

  /// Returns whether it is about somebody or something.
  pub(crate) fn has_subject(&self) -> bool {
    self.find_field(ExpressionField::SUBJECT).is_some()
  }

  /// Describes its fields with their types: `'subject' (entity), 'killer' (?entity)`; `none` without any.
  pub fn describe_fields(&self) -> String {
    if self.fields.is_empty() {
      return String::from("none");
    }

    self
      .fields
      .iter()
      .map(|field| {
        let optional: &str = if field.is_optional { "?" } else { "" };

        format!("'{}' ({optional}{})", field.name, field.r#type.get_name())
      })
      .collect::<Vec<String>>()
      .join(", ")
  }

  fn ensure_names<'n>(&self, mut names: impl Iterator<Item = &'n str>) -> Result<(), EventError> {
    match names.find(|name| self.find_field(name).is_none()) {
      Some(field) => Err(EventError::FieldNotFound {
        event: self.name.clone(),
        field: String::from(field),
        fields: self.describe_fields(),
      }),
      None => Ok(()),
    }
  }

  fn describe_missing(&self, field: &ExpressionField) -> EventError {
    EventError::FieldMissing {
      event: self.name.clone(),
      field: field.name.to_string(),
      r#type: field.r#type,
    }
  }
}
