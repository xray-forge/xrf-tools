use std::ops::Index;
use std::str::FromStr;
use std::sync::Arc;

use xrf_error::XrfResult;

use crate::binding::LtxSectionRead;
use crate::ltx::{PropertyIter, SectionData};
use crate::syntax::read_engine_float;

/// Resolved section: the parents its header declared, and its fields in written order.
///
/// Field text is shared with every section that inherited it, so a field is replaced through [`Self::insert`], never
/// edited in place.
#[derive(Clone, Default, Debug, PartialEq, Eq)]
pub struct Section {
  pub(crate) inherited: Vec<String>,
  pub(crate) data: SectionData,
  /// Config whose header declared this section, where a dialect recorded one.
  pub(crate) origin: Option<Arc<str>>,
}

impl Section {
  /// Creates an empty section.
  pub fn new() -> Self {
    Default::default()
  }

  /// Returns the number of fields.
  pub fn len(&self) -> usize {
    self.data.len()
  }

  /// Returns whether the section has no fields.
  pub fn is_empty(&self) -> bool {
    self.data.is_empty()
  }

  /// Returns the config that declared this section, where a dialect recorded one.
  pub fn get_origin(&self) -> Option<&str> {
    self.origin.as_deref()
  }

  /// Records the config that declared this section, for a dialect.
  pub fn set_origin(&mut self, origin: Arc<str>) {
    self.origin = Some(origin);
  }

  /// Iterates over the fields in written order.
  pub fn iter(&self) -> PropertyIter<'_> {
    PropertyIter {
      inner: self.data.iter(),
    }
  }

  /// Iterates over the fields with their shared handles, so a caller can hold a key without copying it.
  pub(crate) fn iter_shared(&self) -> impl Iterator<Item = (&Arc<str>, &Arc<str>)> {
    self.data.iter()
  }

  /// Releases spare capacity.
  pub(crate) fn shrink_to_fit(&mut self) {
    self.data.shrink_to_fit();
    self.inherited.shrink_to_fit();
  }

  /// Returns whether the section has the field `key`.
  pub fn contains_key(&self, key: &str) -> bool {
    self.data.contains_key(key)
  }

  /// Sets a field, copying its text; an existing key keeps its position.
  ///
  /// [`Self::insert_shared`] takes text that is already shared.
  pub fn insert<K, V>(&mut self, key: K, value: V)
  where
    K: AsRef<str>,
    V: AsRef<str>,
  {
    self.data.insert(Arc::from(key.as_ref()), Arc::from(value.as_ref()));
  }

  /// Reserves room for `additional` more fields.
  pub fn reserve(&mut self, additional: usize) {
    self.data.reserve(additional);
  }

  /// Sets a field from shared text, without copying it.
  pub fn insert_shared(&mut self, key: Arc<str>, value: Arc<str>) {
    self.data.insert(key, value);
  }

  /// Copies another section's fields into this one, sharing their text. An existing key keeps its position and takes
  /// the new value.
  pub(crate) fn extend_shared(&mut self, section: &Self) {
    self.data.extend(
      section
        .data
        .iter()
        .map(|(key, value)| (Arc::clone(key), Arc::clone(value))),
    );
  }

  /// Returns whether the section names `parent_section` as a parent, compared case-sensitively.
  pub fn inherits_section(&self, parent_section: &str) -> bool {
    self.inherited.iter().any(|inherited| inherited == parent_section)
  }

  /// Adds a parent after the ones already declared.
  pub fn inherit<S>(&mut self, parent_section: S)
  where
    S: Into<String>,
  {
    self.inherited.push(parent_section.into());
  }

  /// Moves another section's fields into this one, replacing the values of existing keys.
  pub fn merge(&mut self, section: Self) {
    self.data.extend(section.data);
  }

  /// Returns the value of the field `key`.
  pub fn get(&self, key: &str) -> Option<&str> {
    self.data.get(key).map(|value| &**value)
  }

  /// Returns the value as `CInifile::r_bool` reads it, or `None` when the section lacks the key.
  pub fn get_bool(&self, key: &str) -> Option<bool> {
    LtxSectionRead::get_bool(self, key)
  }

  /// Returns the value as `CInifile::r_float` reads it, through `atof`, or `None` when the section lacks the key.
  pub fn get_f32(&self, key: &str) -> Option<f32> {
    self.get(key).map(read_engine_float)
  }

  /// Returns a required field parsed strictly as `T`.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the section lacks the field, or its value is not a valid `T`.
  pub fn read_field<T: FromStr>(&self, key: &str) -> XrfResult<T> {
    LtxSectionRead::read_field(self, key)
  }

  /// Returns an optional field parsed strictly as `T`, or `None` when the section lacks the key.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the value is not a valid `T`.
  pub fn read_optional_field<T: FromStr>(&self, key: &str) -> XrfResult<Option<T>> {
    LtxSectionRead::read_optional_field(self, key)
  }

  /// Removes the field `key` and returns its value.
  pub fn remove(&mut self, key: &str) -> Option<Arc<str>> {
    self.data.shift_remove(key)
  }
}

impl LtxSectionRead for Section {
  fn get(&self, key: &str) -> Option<&str> {
    Self::get(self, key)
  }
}

impl<S: AsRef<str>> Index<S> for Section {
  type Output = str;

  fn index(&self, index: S) -> &str {
    let section: &str = index.as_ref();

    match self.get(section) {
      Some(property) => property,
      None => panic!("Key `{section}` does not exist"),
    }
  }
}

#[cfg(test)]
mod test {
  use crate::ltx::Section;

  #[test]
  fn property_replace() {
    let mut props: Section = Section::new();

    assert_eq!(props.len(), 0);

    props.insert("k1", "v1");

    assert_eq!(props.len(), 1);
    assert_eq!(props.get("k1"), Some("v1"));

    props.insert("k1", "v2");

    assert_eq!(props.len(), 1);
    assert_eq!(props.get("k1"), Some("v2"));
  }

  #[test]
  fn reads_a_value_the_way_the_engine_does_and_nothing_for_a_missing_key() {
    let mut section: Section = Section::new();

    section.insert("flag", "On");
    section.insert("number", " -0.25 ; kept");

    assert_eq!(section.get_bool("flag"), Some(true));
    assert_eq!(section.get_f32("number"), Some(-0.25));
    assert_eq!(section.get_bool("missing"), None);
    assert_eq!(section.get_f32("missing"), None);
  }

  #[test]
  fn reads_a_record_field_strictly_and_says_which_one_failed() {
    let mut section: Section = Section::new();

    section.insert("count", "4");
    section.insert("broken", "4.5");

    assert_eq!(section.read_field::<u32>("count").unwrap(), 4);
    assert_eq!(section.read_optional_field::<u32>("count").unwrap(), Some(4));
    assert_eq!(section.read_optional_field::<u32>("missing").unwrap(), None);
    assert!(
      section
        .read_field::<u32>("missing")
        .unwrap_err()
        .to_string()
        .contains("Field 'missing' was not found")
    );
    assert!(
      section
        .read_field::<u32>("broken")
        .unwrap_err()
        .to_string()
        .contains("'broken' value '4.5', valid u32 is expected")
    );
    assert!(section.read_optional_field::<u32>("broken").is_err());
  }

  #[test]
  fn property_remove() {
    let mut props = Section::new();

    props.insert("k1", "v1");
    props.insert("k1", "v2");

    assert_eq!(props.remove("k1").as_deref(), Some("v2"));
    assert!(!props.contains_key("k1"));
  }
}
