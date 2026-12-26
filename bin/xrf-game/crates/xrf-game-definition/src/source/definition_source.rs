/// Definition file of a layer, not yet parsed.
#[derive(Clone, Debug)]
pub struct DefinitionSource {
  /// Path shown in issues, unique across all layers.
  pub path: String,
  /// UTF-8 text of the file.
  pub bytes: Vec<u8>,
}
