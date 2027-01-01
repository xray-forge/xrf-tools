use std::sync::Arc;

use crate::call::definition_calls::DefinitionCalls;
use crate::tree::definition_entry::DefinitionEntry;

/// Place in the definitions of a kind where calls may stand for records.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DefinitionCallPlace {
  /// Names of the path to it, [`Self::NUMBER`] for a record of a list and [`Self::NAME`] for a name
  /// of the author's.
  pub path: Vec<String>,
  /// Whether it holds a list of calls, each numbered, and not one.
  pub is_list: bool,
  pub calls: Arc<DefinitionCalls>,
}

impl DefinitionCallPlace {
  /// Stands for the number of a record.
  pub const NUMBER: &'static str = "#";

  /// Stands for any name.
  pub const NAME: &'static str = "*";

  /// Returns whether `path` leads to it.
  pub(crate) fn is_at(&self, path: &str) -> bool {
    let mut names = path.split('.');

    self.path.iter().all(|expected| {
      names.next().is_some_and(|name| match expected.as_str() {
        Self::NUMBER => DefinitionEntry::is_numbered(name),
        Self::NAME => true,
        expected => expected == name,
      })
    }) && names.next().is_none()
  }
}
