use xrf_ltx::{LtxSectionRead, Section, read_engine_float};
use xrf_text::read_engine_integer;

use crate::import::config_reader::ConfigReader;

/// Section of `system.ltx` that tells its [`ConfigReader`] which of its keys are read.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ConfigSection<'a> {
  reader: &'a ConfigReader<'a>,
  name: &'a str,
  section: &'a Section,
}

impl<'a> ConfigSection<'a> {
  /// Words by which configs switch something off. X-Ray takes any word that does not switch it on.
  const OFF_WORDS: [&'static str; 4] = ["off", "no", "false", "0"];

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

  /// Returns the number of `key` as X-Ray reads it, and notes one that is not wholly a number.
  pub(crate) fn get_f32(self, key: &str) -> Option<f32> {
    let text: &str = self.get(key)?;
    let number: f32 = self.section.get_f32(key)?;

    self.note_number(key, text, number);

    Some(number)
  }

  /// Returns the number that `item` of the list at `key` is as X-Ray reads it, and notes one that is not wholly a
  /// number.
  pub(crate) fn read_item_f32(self, key: &str, item: &str) -> f32 {
    let number: f32 = read_engine_float(item);

    self.note_number(key, item, number);

    number
  }

  /// Notes that `text` at `key` is not wholly a number, if so, and is read as `number`.
  fn note_number(self, key: &str, text: &str, number: f32) {
    if text.trim().parse::<f32>().is_err() {
      let message: String = format!("'{text}' is no number, and is imported as {number}, which X-Ray reads of it");

      self.reader.note_malformed(self.name, key, message);
    }
  }

  /// Returns the whole number of `key` as X-Ray reads it, and notes one that is not wholly a whole number.
  pub(crate) fn get_i32(self, key: &str) -> Option<i32> {
    self.get(key).map(|text| self.read_i32(key, text))
  }

  /// Returns the whole number that `text`, the value of `key` or an item of its list, is to X-Ray, and notes one that
  /// is not wholly a whole number.
  ///
  /// X-Ray drops the space inside a value as it loads a config (`_parse`), so `1 7` without its comma is 17.
  pub(crate) fn read_i32(self, key: &str, text: &str) -> i32 {
    let text: &str = text.trim();
    let joined: String = text.split_whitespace().collect();
    let number: i32 = read_engine_integer(&joined);

    if text.parse::<i32>().is_err() {
      let message: String =
        format!("'{text}' is no whole number, and is imported as {number}, which X-Ray reads of it");

      self.reader.note_malformed(self.name, key, message);
    }

    number
  }

  /// Returns the switch of `key` as X-Ray reads it, and notes a word that is none of its own.
  pub(crate) fn get_bool(self, key: &str) -> Option<bool> {
    let text: &str = self.get(key)?;
    let is_on: bool = self.section.get_bool(key)?;

    if !is_on
      && !Self::OFF_WORDS
        .iter()
        .any(|word| text.trim().eq_ignore_ascii_case(word))
    {
      let message: String = format!("'{text}' is neither on nor off, and is imported as off, which X-Ray reads of it");

      self.reader.note_malformed(self.name, key, message);
    }

    Some(is_on)
  }

  pub(crate) fn contains_key(self, key: &str) -> bool {
    self.get(key).is_some()
  }

  /// Counts `keys` as read, since the game or another import reads them.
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

  fn get_bool(&self, key: &str) -> Option<bool> {
    Self::get_bool(*self, key)
  }
}
