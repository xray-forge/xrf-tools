/// Why a schema does not take a path a definition writes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum DefinitionPathError {
  /// No field has the name `path` ends with, so nothing reads it.
  Unknown {
    path: String,
    closest: Option<&'static str>,
  },
  /// The field at `path` is written another way than it is declared.
  Misshapen { path: String, reason: &'static str },
}

impl DefinitionPathError {
  /// Returns the path it speaks of: that of the first name no schema takes.
  pub(crate) fn get_path(&self) -> &str {
    match self {
      Self::Unknown { path, .. } | Self::Misshapen { path, .. } => path,
    }
  }

  pub(crate) fn is_unknown(&self) -> bool {
    matches!(self, Self::Unknown { .. })
  }

  /// Returns what is wrong with that path, said of it.
  pub(crate) fn describe(&self) -> String {
    match self {
      Self::Unknown { closest: None, .. } => String::from("nothing reads it"),
      Self::Unknown {
        closest: Some(closest), ..
      } => format!("nothing reads it; did you mean '{closest}'?"),
      Self::Misshapen { reason, .. } => String::from(*reason),
    }
  }
}
