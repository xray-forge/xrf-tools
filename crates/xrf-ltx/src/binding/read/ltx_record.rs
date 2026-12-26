use crate::binding::{LtxFieldIndex, LtxRead, LtxSectionRead};
use crate::syntax::{ROOT_SECTION, fold_section_name};

/// Section of a record file as [`crate::LtxRecordReader`] parsed it, its text borrowed from the file.
///
/// Through [`LtxRead`] it acts as a config holding only this section. A repeated key keeps its first place and last
/// value.
#[derive(Default)]
pub struct LtxRecord<'t> {
  name: &'t str,
  /// Fields in written order.
  fields: Vec<LtxRecordField<'t>>,
  keys: LtxFieldIndex,
}

/// Field of a record, as written.
struct LtxRecordField<'t> {
  key: &'t str,
  value: &'t str,
}

impl<'t> LtxRecord<'t> {
  /// Returns the section's name, empty for fields written before any header.
  pub fn get_name(&self) -> &'t str {
    self.name
  }

  pub fn is_empty(&self) -> bool {
    self.fields.is_empty()
  }

  /// Resets the record to the empty section `name`.
  pub(crate) fn open(&mut self, name: &'t str) {
    self.name = name;
    self.fields.clear();
    self.keys.clear();
  }

  /// Resets the record to the root section, which holds the fields written before any header.
  pub(crate) fn open_root(&mut self) {
    self.open(ROOT_SECTION);
  }

  /// Sets a field; a key already set keeps its place.
  pub(crate) fn set(&mut self, key: &'t str, value: &'t str) {
    let fields: &[LtxRecordField<'_>] = &self.fields;

    match self.keys.find(key, |index| fields[index].key) {
      Some(index) => self.fields[index].value = value,
      None => {
        self.fields.push(LtxRecordField { key, value });

        let fields: &[LtxRecordField<'_>] = &self.fields;

        self.keys.push(|index| fields[index].key);
      }
    }
  }

  #[cfg(test)]
  pub(crate) fn fields(&self) -> impl Iterator<Item = (&'t str, &'t str)> + '_ {
    self.fields.iter().map(|field| (field.key, field.value))
  }
}

impl<'t> LtxRead for LtxRecord<'t> {
  type Section = Self;

  /// Returns this record when `name` is its name in any case.
  fn section(&self, name: &str) -> Option<&Self> {
    (name == self.name || fold_section_name(name) == fold_section_name(self.name)).then_some(self)
  }
}

impl LtxSectionRead for LtxRecord<'_> {
  fn get(&self, key: &str) -> Option<&str> {
    self
      .keys
      .find(key, |index| self.fields[index].key)
      .map(|index| self.fields[index].value)
  }
}
