use std::fmt::{Debug, Display};

use serde::de::value::Error;
use serde::{Serialize, Serializer};
use xrf_error::{XrfError, XrfResult};

use crate::value_rows_level::ValueRowsLevel;

/// A value as rows, one for each number, text or flag inside it by its path, so two values compare line by line:
/// `shapes["dog"].mass = 40.0`.
///
/// It goes by what the value's `Serialize` declares: a field under its name (`.mass`), a map's entry under its key
/// (`["dog"]`), a list's item under its place (`[0]`), an enum's variant by its name, before what the variant holds
/// (`.sphere.radius`). A value left unset is `null` and an empty list or map `[]` or `{}`. Numbers are written whole,
/// an infinite one as `inf`. The rows are sorted, so a hash map's order changes none.
#[derive(Default)]
pub struct ValueRows {
  pub(crate) rows: Vec<String>,
  /// The path of the value being written.
  pub(crate) path: String,
}

impl ValueRows {
  /// Lists the rows of `value`.
  ///
  /// # Errors
  ///
  /// Returns an error where the value refuses to serialize, or a map's key holds more than one value.
  pub fn list<T: Serialize + ?Sized>(value: &T) -> XrfResult<Vec<String>> {
    let mut target: Self = Self::default();

    value
      .serialize(&mut target)
      .map_err(|error| XrfError::serialization(error.to_string()))?;
    target.rows.sort_unstable();

    Ok(target.rows)
  }

  /// Writes `value` as the row of the current path; alone where there is none, as a map's key is read.
  pub(crate) fn push(&mut self, value: impl Display) {
    self.rows.push(if self.path.is_empty() {
      value.to_string()
    } else {
      format!("{} = {value}", self.path)
    });
  }

  fn push_debug(&mut self, value: impl Debug) {
    self.push(format_args!("{value:?}"));
  }

  /// Adds the field or variant `name` to the path.
  pub(crate) fn enter(&mut self, name: &str) {
    if !self.path.is_empty() {
      self.path.push('.');
    }

    self.path.push_str(name);
  }
}

/// Writes each of these types as its `Debug` text, which for a number is the shortest that reads back the same.
macro_rules! serialize_debug {
  ($($method:ident: $value:ty),+ $(,)?) => {
    $(fn $method(self, value: $value) -> Result<(), Error> {
      self.push_debug(value);

      Ok(())
    })+
  };
}

impl<'a> Serializer for &'a mut ValueRows {
  type Ok = ();
  type Error = Error;
  type SerializeSeq = ValueRowsLevel<'a>;
  type SerializeTuple = ValueRowsLevel<'a>;
  type SerializeTupleStruct = ValueRowsLevel<'a>;
  type SerializeTupleVariant = ValueRowsLevel<'a>;
  type SerializeMap = ValueRowsLevel<'a>;
  type SerializeStruct = ValueRowsLevel<'a>;
  type SerializeStructVariant = ValueRowsLevel<'a>;

  serialize_debug!(
    serialize_bool: bool,
    serialize_i8: i8,
    serialize_i16: i16,
    serialize_i32: i32,
    serialize_i64: i64,
    serialize_u8: u8,
    serialize_u16: u16,
    serialize_u32: u32,
    serialize_u64: u64,
    serialize_f32: f32,
    serialize_f64: f64,
    serialize_char: char,
    serialize_str: &str,
    serialize_bytes: &[u8],
  );

  fn serialize_none(self) -> Result<(), Error> {
    self.push("null");

    Ok(())
  }

  fn serialize_some<T: Serialize + ?Sized>(self, value: &T) -> Result<(), Error> {
    value.serialize(self)
  }

  fn serialize_unit(self) -> Result<(), Error> {
    self.push("null");

    Ok(())
  }

  fn serialize_unit_struct(self, name: &'static str) -> Result<(), Error> {
    self.push(name);

    Ok(())
  }

  fn serialize_unit_variant(self, _name: &'static str, _index: u32, variant: &'static str) -> Result<(), Error> {
    self.push(variant);

    Ok(())
  }

  fn serialize_newtype_struct<T: Serialize + ?Sized>(self, _name: &'static str, value: &T) -> Result<(), Error> {
    value.serialize(self)
  }

  fn serialize_newtype_variant<T: Serialize + ?Sized>(
    self,
    _name: &'static str,
    _index: u32,
    variant: &'static str,
    value: &T,
  ) -> Result<(), Error> {
    let outer: usize = self.path.len();

    self.enter(variant);
    value.serialize(&mut *self)?;
    self.path.truncate(outer);

    Ok(())
  }

  fn serialize_seq(self, _length: Option<usize>) -> Result<ValueRowsLevel<'a>, Error> {
    Ok(ValueRowsLevel::new(self, None, "[]"))
  }

  fn serialize_tuple(self, _length: usize) -> Result<ValueRowsLevel<'a>, Error> {
    Ok(ValueRowsLevel::new(self, None, "[]"))
  }

  fn serialize_tuple_struct(self, _name: &'static str, _length: usize) -> Result<ValueRowsLevel<'a>, Error> {
    Ok(ValueRowsLevel::new(self, None, "[]"))
  }

  fn serialize_tuple_variant(
    self,
    _name: &'static str,
    _index: u32,
    variant: &'static str,
    _length: usize,
  ) -> Result<ValueRowsLevel<'a>, Error> {
    Ok(ValueRowsLevel::new(self, Some(variant), "[]"))
  }

  fn serialize_map(self, _length: Option<usize>) -> Result<ValueRowsLevel<'a>, Error> {
    Ok(ValueRowsLevel::new(self, None, "{}"))
  }

  fn serialize_struct(self, _name: &'static str, _length: usize) -> Result<ValueRowsLevel<'a>, Error> {
    Ok(ValueRowsLevel::new(self, None, "{}"))
  }

  fn serialize_struct_variant(
    self,
    _name: &'static str,
    _index: u32,
    variant: &'static str,
    _length: usize,
  ) -> Result<ValueRowsLevel<'a>, Error> {
    Ok(ValueRowsLevel::new(self, Some(variant), "{}"))
  }
}

#[cfg(test)]
mod tests {
  use std::collections::BTreeMap;

  use super::*;

  #[derive(Serialize)]
  struct Creature {
    mass: f32,
    shape: Shape,
    sound: Option<&'static str>,
    range: (f32, f32),
  }

  #[derive(Serialize)]
  #[serde(rename_all = "snake_case")]
  enum Shape {
    Sphere { radius: f32 },
    Scaled(f32),
    Missing,
  }

  #[derive(Serialize)]
  struct Creatures {
    creatures: BTreeMap<&'static str, Creature>,
    counts: BTreeMap<u16, Vec<u8>>,
    shapes: Vec<Shape>,
    names: BTreeMap<u16, u16>,
  }

  #[test]
  fn lists_every_value_by_its_path() {
    let creatures: Creatures = Creatures {
      creatures: BTreeMap::from([
        (
          "dog",
          Creature {
            mass: 40.1,
            shape: Shape::Sphere { radius: f32::INFINITY },
            sound: Some("dog\\bark: {"),
            range: (1.0, -0.0),
          },
        ),
        (
          "a: \"b\"",
          Creature {
            mass: 1.62e-5,
            shape: Shape::Missing,
            sound: None,
            range: (0.0, 0.0),
          },
        ),
      ]),
      counts: BTreeMap::from([(7, Vec::new()), (8, vec![3, 1])]),
      shapes: vec![Shape::Scaled(2.0)],
      names: BTreeMap::new(),
    };

    assert_eq!(
      ValueRows::list(&creatures).unwrap(),
      [
        "counts[7] = []",
        "counts[8][0] = 3",
        "counts[8][1] = 1",
        r#"creatures["a: \"b\""].mass = 1.62e-5"#,
        r#"creatures["a: \"b\""].range[0] = 0.0"#,
        r#"creatures["a: \"b\""].range[1] = 0.0"#,
        r#"creatures["a: \"b\""].shape = missing"#,
        r#"creatures["a: \"b\""].sound = null"#,
        r#"creatures["dog"].mass = 40.1"#,
        r#"creatures["dog"].range[0] = 1.0"#,
        r#"creatures["dog"].range[1] = -0.0"#,
        r#"creatures["dog"].shape.sphere.radius = inf"#,
        r#"creatures["dog"].sound = "dog\\bark: {""#,
        "names = {}",
        "shapes[0].scaled = 2.0",
      ]
    );
  }

  #[test]
  fn refuses_a_key_of_several_values() {
    assert!(
      ValueRows::list(&BTreeMap::from([((1, 2), 3)]))
        .unwrap_err()
        .to_string()
        .contains("holds 2 values")
    );
  }
}
