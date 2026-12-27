/// File a command generates.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GeneratedFile {
  /// Path under the output directory, with `/` separators.
  pub path: String,
  pub text: String,
}
