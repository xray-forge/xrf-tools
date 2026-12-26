/// File of a game's definition documentation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DefinitionDocument {
  /// Path under the documentation's directory, with `/` separators.
  pub path: String,
  pub text: String,
}
