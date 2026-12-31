use xrf_definition::DefinitionSource;

/// Definition file written by an import.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DefinitionImportFile {
  /// Path under a tree's `definitions`, with `/` separators.
  pub path: String,
  pub text: String,
  /// Number of definitions in the file.
  pub definitions: usize,
}

impl DefinitionImportFile {
  /// Returns the file as the game reads it.
  pub(crate) fn to_source(&self) -> DefinitionSource {
    DefinitionSource {
      path: self.path.clone(),
      bytes: self.text.clone().into_bytes(),
    }
  }
}
