/// Lines of a written definition under one header.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct WrittenPart {
  /// Part the header names, empty for the definition itself.
  pub(crate) name: String,
  pub(crate) lines: Vec<String>,
}
