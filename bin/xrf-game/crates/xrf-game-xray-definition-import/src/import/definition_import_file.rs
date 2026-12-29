/// Definition file written by an import.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DefinitionImportFile {
  /// Path under a tree's `definitions`, with `/` separators.
  pub path: String,
  pub text: String,
  /// Number of definitions in the file.
  pub definitions: usize,
}
