use xrf_ltx::{LtxSectionRead, Section};

use crate::import::config_reader::ConfigReader;

/// Section of `system.ltx` that tells its [`ConfigReader`] which of its keys are read.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ConfigSection<'a> {
  reader: &'a ConfigReader<'a>,
  name: &'a str,
  section: &'a Section,
}

impl<'a> ConfigSection<'a> {
  /// Creates a section of `reader`, `name` being its name there.
  pub(crate) fn new(reader: &'a ConfigReader<'a>, name: &'a str, section: &'a Section) -> Self {
    Self { reader, name, section }
  }

  /// Returns the name as `system.ltx` stores it, whatever the case it was asked for in.
  pub(crate) fn get_name(self) -> &'a str {
    self.name
  }

  pub(crate) fn get(self, key: &str) -> Option<&'a str> {
    let value: Option<&'a str> = self.section.get(key);

    if value.is_some() {
      self.reader.mark(self.name, key);
    }

    value
  }

  pub(crate) fn get_f32(self, key: &str) -> Option<f32> {
    self.get(key)?;
    self.section.get_f32(key)
  }

  pub(crate) fn get_bool(self, key: &str) -> Option<bool> {
    self.get(key)?;
    self.section.get_bool(key)
  }

  pub(crate) fn contains_key(self, key: &str) -> bool {
    self.get(key).is_some()
  }

  /// Counts `keys` as read, since the game reads them of the config itself.
  pub(crate) fn skip(self, keys: &[&str]) {
    for key in keys {
      self.reader.mark(self.name, key);
    }
  }

  /// Lists every key in the section's order. A listed key counts as read only once its value is asked for.
  pub(crate) fn list_keys(self) -> impl Iterator<Item = &'a str> {
    self.section.iter().map(|(key, _)| key)
  }

  /// Iterates over the keys and values, each counting as read.
  pub(crate) fn iter(self) -> impl Iterator<Item = (&'a str, &'a str)> {
    self.list_keys().filter_map(move |key| Some((key, self.get(key)?)))
  }
}

impl LtxSectionRead for ConfigSection<'_> {
  fn get(&self, key: &str) -> Option<&str> {
    Self::get(*self, key)
  }
}
