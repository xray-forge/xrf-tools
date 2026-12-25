/// One file of a documentation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DefinitionDocument {
  /// Its path under the documentation's directory, parted by `/`.
  pub path: String,
  pub text: String,
}
