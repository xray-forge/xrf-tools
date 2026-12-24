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
