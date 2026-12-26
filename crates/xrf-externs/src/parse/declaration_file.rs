use std::path::PathBuf;

/// TypeScript file under the declarations root that calls `extern`.
pub(crate) struct DeclarationFile {
  /// Path the file is read from.
  pub location: PathBuf,
  /// Path in the manifest: relative to the root, with `/` separators.
  pub path: String,
  /// Contents of the file when it was found.
  pub text: String,
}
