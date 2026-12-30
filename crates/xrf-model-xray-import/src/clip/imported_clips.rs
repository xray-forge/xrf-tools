use xrf_collections::BTreeMap;
use xrf_gltf::GltfContent;
use xrf_model_definition::{ClipSetDefinition, DefinitionText};
use xrf_vfs::XrayLogicalPath;

/// Clips of a motion bank, or of a part of it, written as one glTF file.
#[derive(Debug)]
pub struct ImportedClips {
  /// Place of the written file in its tree.
  pub path: XrayLogicalPath,
  pub content: GltfContent,
  /// Name of the clip set.
  pub name: String,
  pub clip_set: ClipSetDefinition,
  /// Clips, and the bones whose translation was left out of them because it is not a number.
  pub skipped_translations: BTreeMap<String, Vec<String>>,
}

impl ImportedClips {
  /// Writes the clip set as LTX.
  pub fn format_definitions(&self) -> String {
    let mut text: DefinitionText = DefinitionText::default();

    self.clip_set.write(&self.name, &mut text);

    text.into_string()
  }
}
