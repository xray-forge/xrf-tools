/// Reason a schema refuses a field's path.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum DefinitionPathError {
  /// No field has the last name of `path`, so nothing reads it.
  Unknown {
    path: String,
    closest: Option<&'static str>,
  },
  /// The field at `path` is not written in its declared shape.
  Misshapen { path: String, reason: &'static str },
  /// The field at `path` belongs to a variant, and `field` names none.
  Unpicked { path: String, field: &'static str },
}

impl DefinitionPathError {
  /// Returns the path up to the first name the schema refuses.
  pub(crate) fn get_path(&self) -> &str {
    match self {
      Self::Unknown { path, .. } | Self::Misshapen { path, .. } | Self::Unpicked { path, .. } => path,
    }
  }

  /// Returns the reason, phrased with the path as its subject.
  pub(crate) fn describe(&self) -> String {
    match self {
      Self::Unknown { closest: None, .. } => String::from("nothing reads it"),
      Self::Unknown {
        closest: Some(closest), ..
      } => format!("nothing reads it; did you mean '{closest}'?"),
      Self::Misshapen { reason, .. } => String::from(*reason),
      Self::Unpicked { field, .. } => format!("is read only once '{field}' is written"),
    }
  }
}
