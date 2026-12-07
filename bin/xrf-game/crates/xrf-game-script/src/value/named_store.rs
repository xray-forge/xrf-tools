use std::collections::BTreeMap;

use xrf_game_objects::{StateDigest, StateHasher};

use crate::value::script_value::ScriptValue;

/// The values mods keep on one object by name, as Anomaly's scripts keep `se_save_var` and per-object tables: ordered
/// by name, so saves and digests read them in one order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NamedStore {
  values: BTreeMap<String, ScriptValue>,
}

impl NamedStore {
  /// Returns the value named `name`; `None` when none is kept.
  pub fn get(&self, name: &str) -> Option<&ScriptValue> {
    self.values.get(name)
  }

  /// Keeps `value` as `name`, returning the value it replaced.
  pub fn set(&mut self, name: &str, value: ScriptValue) -> Option<ScriptValue> {
    self.values.insert(String::from(name), value)
  }

  /// Forgets the value named `name`, returning it.
  pub fn remove(&mut self, name: &str) -> Option<ScriptValue> {
    self.values.remove(name)
  }

  pub fn is_empty(&self) -> bool {
    self.values.is_empty()
  }

  /// Returns every value with its name, in name order.
  pub fn iter(&self) -> impl Iterator<Item = (&str, &ScriptValue)> {
    self.values.iter().map(|(name, value)| (name.as_str(), value))
  }
}

impl StateDigest for NamedStore {
  fn digest(&self, hasher: &mut StateHasher) {
    self.values.digest(hasher);
  }
}
