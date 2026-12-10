use std::path::PathBuf;

/// One TypeScript file under the declarations root that calls `extern`.
pub(crate) struct DeclarationFile {
  /// Where the file is read from.
  pub location: PathBuf,
  /// The path the manifest names it by: relative to the root, with `/` separators.
  pub path: String,
  /// What the file held when it was found.
  pub text: String,
}
