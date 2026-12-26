use serde::Serialize;
use serde::de::value::Error;
use serde::ser::{
  Error as _, SerializeMap, SerializeSeq, SerializeStruct, SerializeStructVariant, SerializeTuple,
  SerializeTupleStruct, SerializeTupleVariant,
};

use crate::value_rows::ValueRows;

/// A struct, map or list being written, each entry under the path it adds to its own.
pub struct ValueRowsLevel<'a> {
  target: &'a mut ValueRows,
  /// Length of the path to go back to once it ends, before the name of the variant holding it.
  outer: usize,
  /// Length of its own path, which each entry's follows.
  own: usize,
  /// Entries written so far.
  count: usize,
  /// What it is written as with no entry.
  empty: &'static str,
}

impl<'a> ValueRowsLevel<'a> {
  /// Opens a level at the path of `target`, under the name of the `variant` holding it where one does.
  pub(crate) fn new(target: &'a mut ValueRows, variant: Option<&str>, empty: &'static str) -> Self {
    let outer: usize = target.path.len();

    if let Some(variant) = variant {
      target.enter(variant);
    }

    Self {
      outer,
      own: target.path.len(),
      count: 0,
      empty,
      target,
    }
  }

  fn write_field<T: Serialize + ?Sized>(&mut self, name: &str, value: &T) -> Result<(), Error> {
    self.target.enter(name);
    self.write_entry(value)
  }

  fn write_item<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
    self.target.path.push_str(&format!("[{}]", self.count));
    self.write_entry(value)
  }

  /// Writes `value` under the path its entry was given, and goes back to the level's own.
  fn write_entry<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
    value.serialize(&mut *self.target)?;
    self.target.path.truncate(self.own);
    self.count += 1;

    Ok(())
  }

  fn close(self) {
    if self.count == 0 {
      self.target.push(self.empty);
    }

    self.target.path.truncate(self.outer);
  }
}

/// Writes a level of unnamed items, each under its place.
macro_rules! impl_items {
  ($($level:ident::$method:ident),+ $(,)?) => {
    $(impl $level for ValueRowsLevel<'_> {
      type Ok = ();
      type Error = Error;

      fn $method<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
        self.write_item(value)
      }

      fn end(self) -> Result<(), Error> {
        self.close();

        Ok(())
      }
    })+
  };
}

/// Writes a level of named fields.
macro_rules! impl_fields {
  ($($level:ident),+ $(,)?) => {
    $(impl $level for ValueRowsLevel<'_> {
      type Ok = ();
      type Error = Error;

      fn serialize_field<T: Serialize + ?Sized>(&mut self, name: &'static str, value: &T) -> Result<(), Error> {
        self.write_field(name, value)
      }

      fn end(self) -> Result<(), Error> {
        self.close();

        Ok(())
      }
    })+
  };
}

impl_items!(
  SerializeSeq::serialize_element,
  SerializeTuple::serialize_element,
  SerializeTupleStruct::serialize_field,
  SerializeTupleVariant::serialize_field,
);

impl_fields!(SerializeStruct, SerializeStructVariant);

impl SerializeMap for ValueRowsLevel<'_> {
  type Ok = ();
  type Error = Error;

  fn serialize_key<T: Serialize + ?Sized>(&mut self, key: &T) -> Result<(), Error> {
    let mut written: ValueRows = ValueRows::default();

    key.serialize(&mut written)?;

    let [key] = written.rows.as_slice() else {
      return Err(Error::custom(format!(
        "a key of the map '{}' holds {} values, and a path takes one",
        self.target.path,
        written.rows.len()
      )));
    };

    self.target.path.push_str(&format!("[{key}]"));

    Ok(())
  }

  fn serialize_value<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
    self.write_entry(value)
  }

  fn end(self) -> Result<(), Error> {
    self.close();

    Ok(())
  }
}
