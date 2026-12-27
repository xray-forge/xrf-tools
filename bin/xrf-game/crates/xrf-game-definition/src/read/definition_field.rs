use xrf_collections::{BTreeMap, OrderedMap};
use xrf_ltx::LtxValue;

use crate::read::definition_item::DefinitionItem;
use crate::read::definition_part::DefinitionPart;
use crate::read::definition_reader::DefinitionReader;
use crate::schema::definition_field_schema::DefinitionFieldSchema;
use crate::schema::definition_presence::DefinitionPresence;
use crate::schema::definition_shape::DefinitionShape;
use crate::source::definition_syntax::DefinitionSyntax;

/// Type of a struct's field: an item, an `Option` of one that may be left out, a `Vec` for a list, or parts by
/// their names: a `BTreeMap`, or an `OrderedMap` where the order written counts.
pub trait DefinitionField: Sized {
  const PRESENCE: DefinitionPresence;

  fn describe() -> DefinitionShape;

  /// Checks that `text` reads into the field.
  ///
  /// # Errors
  ///
  /// Returns the reason it does not, phrased with the field as its subject.
  fn check_text(text: &str) -> Result<(), String>;

  /// Reads `field`, or returns `None` and reports an issue when it does not read.
  fn read(reader: &mut DefinitionReader<'_>, field: &DefinitionFieldSchema) -> Option<Self>;
}

impl<T: DefinitionItem> DefinitionField for T {
  const PRESENCE: DefinitionPresence = DefinitionPresence::Required;

  fn describe() -> DefinitionShape {
    T::describe_item()
  }

  fn check_text(text: &str) -> Result<(), String> {
    T::check_item(text)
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

  fn check_text(text: &str) -> Result<(), String> {
    T::check_item(text)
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

  fn check_text(text: &str) -> Result<(), String> {
    DefinitionSyntax::split_texts(&LtxValue::Text(String::from(text)))?
      .iter()
      .try_for_each(|text| T::check_item(text))
  }

  fn read(reader: &mut DefinitionReader<'_>, field: &DefinitionFieldSchema) -> Option<Self> {
    T::read_list(reader, field)
  }
}

impl<T: DefinitionPart> DefinitionField for BTreeMap<String, T> {
  const PRESENCE: DefinitionPresence = DefinitionPresence::Optional;

  fn describe() -> DefinitionShape {
    DefinitionShape::Map(T::describe)
  }

  fn check_text(_text: &str) -> Result<(), String> {
    Err(String::from("holds parts, each under a name of its own, not a value"))
  }

  fn read(reader: &mut DefinitionReader<'_>, field: &DefinitionFieldSchema) -> Option<Self> {
    reader.read_named_parts(field).map(|parts| parts.into_iter().collect())
  }
}

impl<T: DefinitionPart> DefinitionField for OrderedMap<String, T> {
  const PRESENCE: DefinitionPresence = DefinitionPresence::Optional;

  fn describe() -> DefinitionShape {
    DefinitionShape::OrderedMap(T::describe)
  }

  fn check_text(_text: &str) -> Result<(), String> {
    Err(String::from("holds parts, each under a name of its own, not a value"))
  }

  fn read(reader: &mut DefinitionReader<'_>, field: &DefinitionFieldSchema) -> Option<Self> {
    reader.read_named_parts(field)
  }
}
