/// Definition file that gives sounds their settings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportedSoundFile {
  /// Text in the LTX formatter's layout.
  pub text: String,
  /// Number of presets in the file.
  pub presets: usize,
  /// Number of rules in the file.
  pub rules: usize,
}
