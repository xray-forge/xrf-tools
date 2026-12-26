/// Place of one field in a file. Its path is split between the header and the line at any dot.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct DefinitionSourceField {
  /// Full name of the header: `weapon.wpn_ak74.fire`.
  pub(crate) section: String,
  /// Name in the line: `rate`.
  pub(crate) name: String,
  /// Path inside the definition: `fire.rate`.
  pub(crate) path: String,
}
