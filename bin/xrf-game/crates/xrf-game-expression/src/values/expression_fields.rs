use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_objects::ObjectId;
use xrf_game_serialization::{StateReader, StateSerialize, StateWriter};

use crate::names::expression_field::ExpressionField;
use crate::values::expression_field_entry::ExpressionFieldEntry;
use crate::values::expression_field_value::ExpressionFieldValue;

/// Values of the fields of one evaluation, such as those of the event it is for. A field that holds nothing is left
/// out, as after a death without a killer. A clone shares them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExpressionFields(Arc<[ExpressionFieldEntry]>);

impl ExpressionFields {
  /// Returns the value of the field `name`.
  pub fn get(&self, name: &str) -> Option<&ExpressionFieldValue> {
    self
      .iter()
      .find(|entry| &*entry.field == name)
      .map(|entry| &entry.value)
  }

  /// Returns the entity that the field `name` holds.
  pub fn get_entity(&self, name: &str) -> Option<ObjectId> {
    match self.get(name) {
      Some(ExpressionFieldValue::Entity(entity)) => Some(*entity),
      _ => None,
    }
  }

  /// Returns whom or what the event is about, if it says.
  pub fn get_subject(&self) -> Option<ObjectId> {
    self.get_entity(ExpressionField::SUBJECT)
  }

  /// Returns the fields with `entity` as the subject, in place of any other.
  pub fn with_subject(&self, entity: ObjectId) -> Self {
    if self.get_subject() == Some(entity) {
      return self.clone();
    }

    let subject: ExpressionFieldEntry = ExpressionFieldEntry {
      field: Arc::from(ExpressionField::SUBJECT),
      value: ExpressionFieldValue::Entity(entity),
    };

    [subject].into_iter().chain(self.iter_others().cloned()).collect()
  }

  /// Returns the fields but the subject.
  pub fn without_subject(&self) -> Self {
    self.iter_others().cloned().collect()
  }

  /// Returns each field that holds a value.
  pub fn iter(&self) -> impl Iterator<Item = &ExpressionFieldEntry> {
    self.0.iter()
  }

  fn iter_others(&self) -> impl Iterator<Item = &ExpressionFieldEntry> {
    self.iter().filter(|entry| &*entry.field != ExpressionField::SUBJECT)
  }
}

impl StateSerialize for ExpressionFields {
  fn write<W: StateWriter>(&self, writer: &mut W) {
    self.0.to_vec().write(writer);
  }

  fn read(reader: &mut StateReader<'_>) -> XrfResult<Self> {
    Vec::<ExpressionFieldEntry>::read(reader).map(Self::from_iter)
  }
}

impl FromIterator<ExpressionFieldEntry> for ExpressionFields {
  fn from_iter<I: IntoIterator<Item = ExpressionFieldEntry>>(given: I) -> Self {
    Self(given.into_iter().collect())
  }
}
