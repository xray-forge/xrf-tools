/// Defect of a scheme file: a declaration that cannot be used as written.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LtxSchemeError {
  /// Scheme entry point whose reading found the defect.
  pub entry: String,
  /// File that writes the declaration, where known.
  pub file: Option<String>,
  /// Section scheme it is about, or `None` for the file as a whole.
  pub section: Option<String>,
  /// Field it is about, or `None` for the scheme as a whole.
  pub field: Option<String>,
  pub message: String,
  /// Whether the entry point could not be read, so nothing it declares is known.
  pub is_unreadable: bool,
}

impl LtxSchemeError {
  /// Creates the error of a scheme entry point that cannot be read.
  pub(crate) fn new_unreadable(entry: &str, message: String) -> Self {
    Self {
      entry: entry.into(),
      file: None,
      section: None,
      field: None,
      message,
      is_unreadable: true,
    }
  }
}
