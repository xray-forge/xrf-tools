/// The lines a written definition holds under one header.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct WrittenPart {
  /// The part the header names, empty for the definition itself.
  pub(crate) name: String,
  pub(crate) lines: Vec<String>,
}
