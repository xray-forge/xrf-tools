use std::sync::Arc;

use xrf_collections::{BTreeMap, BTreeSet};
use xrf_error::{XrfError, XrfResult};

use crate::encoding::state_reader::StateReader;
use crate::serialize::state_serialize::StateSerialize;
use crate::serialize::state_writer::StateWriter;

impl StateSerialize for Arc<str> {
  fn write<W: StateWriter>(&self, writer: &mut W) {
    writer.write_str(self);
  }

  fn read(reader: &mut StateReader<'_>) -> XrfResult<Self> {
    reader.read_str().map(Self::from)
  }
}

impl<T: StateSerialize> StateSerialize for Option<T> {
  /// Writes variant `None`, tagged 0, or `Some` with its value, tagged 1.
  fn write<W: StateWriter>(&self, writer: &mut W) {
    match self {
      None => {
        writer.begin_variant("None", 0);
        writer.end_variant();
      }
      Some(value) => {
        writer.begin_variant("Some", 1);
        value.write(writer);
        writer.end_variant();
      }
    }
  }

  fn read(reader: &mut StateReader<'_>) -> XrfResult<Self> {
    let value: Self = match reader.begin_variant()? {
      "None" => None,
      "Some" => Some(T::read(reader)?),
      other => return Err(reader.refuse_variant("Option", other)),
    };

    reader.end_variant()?;

    Ok(value)
  }
}

impl<T: StateSerialize> StateSerialize for Vec<T> {
  fn write<W: StateWriter>(&self, writer: &mut W) {
    writer.begin_sequence(self.len());

    for item in self {
      item.write(writer);
    }

    writer.end_sequence();
  }

  fn read(reader: &mut StateReader<'_>) -> XrfResult<Self> {
    let count: usize = reader.begin_sequence()?;
    let mut items: Self = Self::with_capacity(count);

    for _ in 0..count {
      items.extend(reader.read_item(T::read)?);
    }

    reader.end_sequence()?;

    Ok(items)
  }
}

impl<T: StateSerialize, const N: usize> StateSerialize for [T; N] {
  /// Writes the items in order. The digest omits the length, which the type fixes.
  fn write<W: StateWriter>(&self, writer: &mut W) {
    writer.begin_array(N);

    for item in self {
      item.write(writer);
    }

    writer.end_array();
  }

  fn read(reader: &mut StateReader<'_>) -> XrfResult<Self> {
    reader.begin_array(N)?;

    let mut items: Vec<T> = Vec::with_capacity(N);

    for _ in 0..N {
      items.push(T::read(reader)?);
    }

    reader.end_array()?;

    Self::try_from(items).map_err(|_| XrfError::internal(format!("An array of {N} read another count")))
  }
}

impl<T: StateSerialize + Ord> StateSerialize for BTreeSet<T> {
  fn write<W: StateWriter>(&self, writer: &mut W) {
    writer.begin_sequence(self.len());

    for item in self {
      item.write(writer);
    }

    writer.end_sequence();
  }

  fn read(reader: &mut StateReader<'_>) -> XrfResult<Self> {
    let count: usize = reader.begin_sequence()?;
    let mut items: Self = Self::new();

    for _ in 0..count {
      if let Some(item) = reader.read_item(T::read)?
        && !items.insert(item)
      {
        return Err(XrfError::serialization("A save's set holds an item twice"));
      }
    }

    reader.end_sequence()?;

    Ok(items)
  }
}

impl<K: StateSerialize + Ord, V: StateSerialize> StateSerialize for BTreeMap<K, V> {
  /// Writes the entry count, then each key and its value in key order.
  fn write<W: StateWriter>(&self, writer: &mut W) {
    writer.begin_sequence(self.len());

    for (key, value) in self {
      key.write(writer);
      value.write(writer);
    }

    writer.end_sequence();
  }

  fn read(reader: &mut StateReader<'_>) -> XrfResult<Self> {
    let count: usize = reader.begin_sequence()?;
    let mut entries: Self = Self::new();

    for _ in 0..count {
      // Each is an item of its own, so the value of a dropped key is still read past.
      let key: Option<K> = reader.read_item(K::read)?;
      let value: Option<V> = reader.read_item(V::read)?;
      let (Some(key), Some(value)) = (key, value) else {
        continue;
      };

      if entries.insert(key, value).is_some() {
        return Err(XrfError::serialization("A save's map holds a key twice"));
      }
    }

    reader.end_sequence()?;

    Ok(entries)
  }
}
