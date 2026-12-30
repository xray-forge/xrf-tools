/// Reason that a written path is no field of its definition.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum DefinitionPathError {
  /// No schema declares the field.
  Unknown {
    path: String,
    /// Declared name that it most likely misspells.
    closest: Option<String>,
  },
  /// The field is declared, and written in another shape.
  Misshapen { path: String, reason: &'static str },
}

impl DefinitionPathError {
  /// Creates the error of the field at `path`, whose `reason` is phrased with the field as its subject.
  pub(crate) fn misshapen(path: String, reason: &'static str) -> Self {
    Self::Misshapen { path, reason }
  }

  /// Returns the path of the field at fault, which may be a part of the written one.
  pub(crate) fn get_path(&self) -> &str {
    match self {
      Self::Unknown { path, .. } | Self::Misshapen { path, .. } => path,
    }
  }

  /// Returns the message of an issue, phrased with the field as its subject.
  pub(crate) fn describe(&self) -> String {
    match self {
      Self::Unknown {
        closest: Some(closest), ..
      } => format!("nothing reads it; did you mean '{closest}'?"),
      Self::Unknown { closest: None, .. } => String::from("nothing reads it"),
      Self::Misshapen { reason, .. } => String::from(*reason),
    }
  }
}
