use crate::parse::ExternSourceLocation;

/// Source location of an extern declaration, relative to the declarations root.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExternSourceDescriptor {
  pub path: String,
  pub line: usize,
  pub column: usize,
  /// Last line of the declaration, inclusive.
  pub end_line: usize,
}

impl From<ExternSourceLocation> for ExternSourceDescriptor {
  fn from(location: ExternSourceLocation) -> Self {
    Self {
      path: location.path,
      line: location.line,
      column: location.column,
      end_line: location.end_line,
    }
  }
}
