use std::fmt::Display;

use crate::binding::{LtxRecordWriter, LtxSectionWrite};

/// Writes fields into one section of an [`LtxRecordWriter`], starting the section on the first field set.
pub struct LtxRecordSection<'a> {
  writer: &'a mut LtxRecordWriter,
  name: &'a str,
  /// Whether this section is the writer's open one, so later fields skip the comparison.
  is_open: bool,
}

impl<'a> LtxRecordSection<'a> {
  pub(crate) fn new(writer: &'a mut LtxRecordWriter, name: &'a str) -> Self {
    Self {
      writer,
      name,
      is_open: false,
    }
  }
}

impl LtxSectionWrite for LtxRecordSection<'_> {
  fn set<K, V>(&mut self, key: K, value: V) -> &mut Self
  where
    K: AsRef<str>,
    V: Display,
  {
    if !self.is_open {
      self.is_open = self.writer.open_section(self.name);
    }

    // Fields of a refused section are dropped, and the writer reports the refusal when it finishes.
    if self.is_open {
      self.writer.set_field(key.as_ref(), value);
    }

    self
  }
}
