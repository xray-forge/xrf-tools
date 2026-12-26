use crate::read::definition_reader::DefinitionReader;
use crate::read::definition_value::DefinitionValue;
use crate::schema::definition_field_schema::DefinitionFieldSchema;
use crate::schema::definition_shape::DefinitionShape;

/// Content of a field or of a list's item: a value or a part.
///
/// The item's type decides how its list is written: values on one line, parts as numbered records.
pub trait DefinitionItem: Sized {
  fn describe_item() -> DefinitionShape;

  fn describe_list() -> DefinitionShape;

  /// Checks that `text` reads into one such item; a part refuses every text.
  ///
  /// # Errors
  ///
  /// Returns the reason it does not, phrased with the field as its subject.
  fn check_item(_text: &str) -> Result<(), String> {
    Err(String::from("holds fields of its own, not one value"))
  }

  /// Reads `field`, or returns `None` and reports an issue when it is missing or wrong.
  fn read_item(reader: &mut DefinitionReader<'_>, field: &DefinitionFieldSchema) -> Option<Self>;

  /// Reads `field` as a list, empty when left out, or returns `None` and reports an issue when an item is wrong.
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
