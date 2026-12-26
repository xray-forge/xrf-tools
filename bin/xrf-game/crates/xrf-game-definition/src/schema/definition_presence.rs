/// Meaning of a field left out.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DefinitionPresence {
  /// Failure, except for a part, which is required only when a field it holds is.
  Required,
  /// Unset field, or an empty list.
  Optional,
  /// Default text, read as if it were written.
  Default(&'static str),
}
