use xrf_collections::HashMap;
use xrf_definition::{DefinitionEntry, DefinitionKey, DefinitionLocation};

use crate::verify::definition_scope::DefinitionScope;
use crate::verify::model_definitions::ModelDefinitions;

/// First line in the scope of a check of each definition asked for, found once: many clip sets ask for the same rigs.
pub(crate) struct ScopedLines<'a> {
  scope: &'a DefinitionScope<'a>,
  lines: HashMap<DefinitionKey, Option<&'a DefinitionLocation>>,
}

impl<'a> ScopedLines<'a> {
  pub(crate) fn new(scope: &'a DefinitionScope<'a>) -> Self {
    Self {
      scope,
      lines: HashMap::default(),
    }
  }

  /// Finds the first line in scope of `entry`, the definition `key`.
  pub(crate) fn find(&mut self, key: DefinitionKey, entry: &'a DefinitionEntry) -> Option<&'a DefinitionLocation> {
    if let Some(line) = self.lines.get(&key) {
      return *line;
    }

    let line: Option<&DefinitionLocation> =
      ModelDefinitions::list_lines(entry).find(|it| self.scope.covers(&key, &it.file));

    self.lines.insert(key, line);
    line
  }
}
