use crate::read::definition_item::DefinitionItem;
use crate::read::definition_reader::DefinitionReader;
use crate::schema::definition_field_schema::DefinitionFieldSchema;
use crate::schema::definition_presence::DefinitionPresence;
use crate::schema::definition_shape::DefinitionShape;

/// The type of a struct's field: an item, an `Option` of one where it may be left out, or a `Vec` where it is a list.
pub trait DefinitionField: Sized {
  const PRESENCE: DefinitionPresence;

  fn describe() -> DefinitionShape;

  /// Reads `field`; `None` where it did not read, told as an issue.
  fn read(reader: &mut DefinitionReader<'_>, field: &DefinitionFieldSchema) -> Option<Self>;
}

impl<T: DefinitionItem> DefinitionField for T {
  const PRESENCE: DefinitionPresence = DefinitionPresence::Required;

  fn describe() -> DefinitionShape {
    T::describe_item()
  }

  fn read(reader: &mut DefinitionReader<'_>, field: &DefinitionFieldSchema) -> Option<Self> {
    T::read_item(reader, field)
  }
}

impl<T: DefinitionItem> DefinitionField for Option<T> {
  const PRESENCE: DefinitionPresence = DefinitionPresence::Optional;

  fn describe() -> DefinitionShape {
    T::describe_item()
  }

  fn read(reader: &mut DefinitionReader<'_>, field: &DefinitionFieldSchema) -> Option<Self> {
    if reader.has(field.name) {
      T::read_item(reader, field).map(Some)
    } else {
      Some(None)
    }
  }
}

impl<T: DefinitionItem> DefinitionField for Vec<T> {
  const PRESENCE: DefinitionPresence = DefinitionPresence::Optional;

  fn describe() -> DefinitionShape {
    T::describe_list()
  }

  fn read(reader: &mut DefinitionReader<'_>, field: &DefinitionFieldSchema) -> Option<Self> {
    T::read_list(reader, field)
  }
}
