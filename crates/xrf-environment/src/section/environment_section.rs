use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_engine_target::XrayEngine;

use crate::section::environment_origin::EnvironmentOrigin;
use crate::section::key::{EnvironmentDefault, EnvironmentKey, EnvironmentValue};

/// One section of an environment config as authored: the keys of its table parsed as the engine parses them, and every
/// other key as written.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EnvironmentSection<K: EnvironmentKey> {
  /// The section's name as its header writes it.
  pub name: String,
  /// The config it was read from, as a logical path.
  pub file: String,
  /// Every key of the table the section writes, whether or not this engine reads it.
  #[cfg_attr(feature = "typescript-bindings", specta(type = BTreeMap<String, EnvironmentValue>))]
  pub values: BTreeMap<K, EnvironmentValue>,
  /// Keys outside the table, as written, so a writer can keep them.
  pub extras: BTreeMap<String, String>,
  /// Origin of each written key's value; empty unless the read records them.
  pub origins: BTreeMap<String, EnvironmentOrigin>,
}

impl<K: EnvironmentKey> EnvironmentSection<K> {
  /// Creates an empty section.
  pub fn new(name: impl Into<String>, file: impl Into<String>) -> Self {
    Self {
      extras: BTreeMap::new(),
      file: file.into(),
      name: name.into(),
      origins: BTreeMap::new(),
      values: BTreeMap::new(),
    }
  }

  /// Returns whether the section writes the key.
  pub fn has(&self, key: K) -> bool {
    self.values.contains_key(&key)
  }

  /// Returns the parsed value, where the section writes the key.
  pub fn get(&self, key: K) -> Option<&EnvironmentValue> {
    self.values.get(&key)
  }

  /// Returns the number the engine holds for the key: written, or its default.
  pub fn get_number(&self, key: K, engine: XrayEngine) -> f32 {
    match self.get(key).and_then(EnvironmentValue::as_number) {
      Some(number) => number,
      None => match key.get_use(engine).get_default() {
        Some(EnvironmentDefault::Number(number)) => number,
        _ => 0.0,
      },
    }
  }

  /// Returns the integer the engine holds for the key: written, or its default.
  pub fn get_integer(&self, key: K, engine: XrayEngine) -> i32 {
    match self.get(key).and_then(EnvironmentValue::as_integer) {
      Some(integer) => integer,
      None => match key.get_use(engine).get_default() {
        Some(EnvironmentDefault::Integer(integer)) => integer,
        _ => 0,
      },
    }
  }

  /// Returns the vector of `N` components the engine holds for the key: written, or its default. A component missing
  /// from a written value is zero, as `r_fvector` leaves it.
  pub fn get_vector<const N: usize>(&self, key: K, engine: XrayEngine) -> [f32; N] {
    let components: &[f32] = match self.get(key).and_then(EnvironmentValue::as_vector) {
      Some(written) => written,
      None => match key.get_use(engine).get_default() {
        Some(EnvironmentDefault::Vector(components)) => components,
        _ => &[],
      },
    };

    std::array::from_fn(|index| components.get(index).copied().unwrap_or(0.0))
  }

  /// Returns the flag the engine holds for the key: written, or its default.
  pub fn get_flag(&self, key: K, engine: XrayEngine) -> bool {
    match self.get(key).and_then(EnvironmentValue::as_flag) {
      Some(flag) => flag,
      None => matches!(key.get_use(engine).get_default(), Some(EnvironmentDefault::Flag(true))),
    }
  }

  /// Returns the text the engine holds for the key: written, or its default.
  pub fn get_text(&self, key: K, engine: XrayEngine) -> &str {
    match self.get(key).and_then(EnvironmentValue::as_text) {
      Some(text) => text,
      None => match key.get_use(engine).get_default() {
        Some(EnvironmentDefault::Text(text)) => text,
        _ => "",
      },
    }
  }

  /// Returns the items of the key's list, empty where it is not written.
  pub fn get_list(&self, key: K) -> &[String] {
    self.get(key).and_then(EnvironmentValue::as_list).unwrap_or(&[])
  }
}
