use crate::read::definition_reader::DefinitionReader;
use crate::read::definition_value::DefinitionValue;
use crate::schema::definition_field_schema::DefinitionFieldSchema;
use crate::schema::definition_shape::DefinitionShape;

/// What a field, or each item of a list, holds: a value or a part. A list of values stands on one line, a list of parts
/// is numbered, so the type of an item says how its list is written.
pub trait DefinitionItem: Sized {
  fn describe_item() -> DefinitionShape;

  fn describe_list() -> DefinitionShape;

  /// Checks that `text` reads into one such item, as no part does.
  ///
  /// # Errors
  ///
  /// Returns why it does not, said of the field.
  fn check_item(_text: &str) -> Result<(), String> {
    Err(String::from("holds fields of its own, not one value"))
  }

  /// Reads `field`; `None` where it is missing or wrong, told as an issue.
  fn read_item(reader: &mut DefinitionReader<'_>, field: &DefinitionFieldSchema) -> Option<Self>;

  /// Reads `field` as a list, empty where it is left out; `None` where an item is wrong, told as an issue.
  fn read_list(reader: &mut DefinitionReader<'_>, field: &DefinitionFieldSchema) -> Option<Vec<Self>>;
}

impl<T: DefinitionValue> DefinitionItem for T {
  fn describe_item() -> DefinitionShape {
    DefinitionShape::Value(T::describe())
  }

  fn describe_list() -> DefinitionShape {
    DefinitionShape::List(T::describe())
  }

  fn check_item(text: &str) -> Result<(), String> {
    T::parse(text).map(drop)
  }

  fn read_item(reader: &mut DefinitionReader<'_>, field: &DefinitionFieldSchema) -> Option<Self> {
    reader.read_value(field)
  }

  fn read_list(reader: &mut DefinitionReader<'_>, field: &DefinitionFieldSchema) -> Option<Vec<Self>> {
    reader.read_values(field)
  }
}
