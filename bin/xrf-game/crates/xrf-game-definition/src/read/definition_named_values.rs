use xrf_collections::BTreeMap;

use crate::read::definition_field::DefinitionField;
use crate::read::definition_reader::DefinitionReader;
use crate::read::definition_value::DefinitionValue;
use crate::schema::definition_field_schema::DefinitionFieldSchema;
use crate::schema::definition_presence::DefinitionPresence;
use crate::schema::definition_shape::DefinitionShape;

/// Values under names of their own: `roles.scanner = actor`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DefinitionNamedValues<T>(pub BTreeMap<String, T>);

impl<T: DefinitionValue> DefinitionField for DefinitionNamedValues<T> {
  const PRESENCE: DefinitionPresence = DefinitionPresence::Optional;

  fn describe() -> DefinitionShape {
    DefinitionShape::NamedValues(T::describe())
  }

  fn check_text(_text: &str) -> Result<(), String> {
    Err(String::from("holds values, each under a name of its own, not one"))
  }

  fn read(reader: &mut DefinitionReader<'_>, field: &DefinitionFieldSchema) -> Option<Self> {
    reader.read_named_values(field).map(Self)
  }
}
