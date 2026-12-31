use xrf_collections::{BTreeMap, BTreeSet};

use crate::names::definition_key::DefinitionKey;

/// Names of definitions by kind, for texts that name one after the files are read.
#[derive(Clone, Debug, Default)]
pub struct DefinitionNames {
  pub(crate) kinds: BTreeMap<String, BTreeSet<String>>,
  /// Whether a file did not parse, so that a name that seems missing may be in it.
  pub(crate) is_partial: bool,
}

impl DefinitionNames {
  /// Lists the names of `kind`.
  pub(crate) fn list_kind(&self, kind: &str) -> impl Iterator<Item = &str> {
    self.kinds.get(kind).into_iter().flatten().map(String::as_str)
  }

  /// Checks that a definition `key` is declared.
  ///
  /// # Errors
  ///
  /// Returns the reason it is not found, with the closest name of its kind when one is close.
  pub fn ensure_declared(&self, key: &DefinitionKey) -> Result<(), String> {
    let names: Option<&BTreeSet<String>> = self.kinds.get(&key.kind);

    if names.is_some_and(|names| names.contains(&key.name)) {
      Ok(())
    } else {
      Err(key.describe_missing("nothing", names.into_iter().flatten().map(String::as_str)))
    }
  }
}
