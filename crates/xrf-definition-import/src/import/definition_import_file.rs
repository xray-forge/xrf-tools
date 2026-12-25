use serde::Serialize;

/// One definition file an import writes.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct DefinitionImportFile {
  /// Its path under a tree's `definitions`, `/` between its parts.
  pub path: String,
  pub text: String,
  /// How many definitions it holds.
  pub definitions: usize,
}
