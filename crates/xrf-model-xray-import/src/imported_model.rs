use xrf_collections::BTreeMap;
use xrf_gltf::GltfContent;
use xrf_model_definition::{ClipSetDefinition, DefinitionText, ModelDefinition, RigDefinition};
use xrf_vfs::{XrayAsset, XrayLogicalPath};

/// A model written as glTF, the textures it names, and what its definitions say.
#[derive(Debug)]
pub struct ImportedModel {
  /// Place of the glTF file in the tree it is written to.
  pub path: XrayLogicalPath,
  pub content: GltfContent,
  /// Key of all that the file holds, but for its materials and the name of the model. Models with one key look alike.
  pub key: [u8; 16],
  /// Name of the material of each part.
  pub materials: Vec<String>,
  /// Name of the model's definitions.
  pub name: String,
  /// Definition of the model, without its rig.
  pub definition: ModelDefinition,
  pub rig: RigDefinition,
  /// Clips of the motions the model holds itself.
  pub clip_set: Option<ClipSetDefinition>,
  /// Ini text for the object that owns the model.
  pub user_data: Option<String>,
  /// Textures the file names, which belong in the same tree at their own logical paths.
  pub textures: Vec<XrayAsset>,
  /// References of the textures that were not found, in lower case.
  pub missing_textures: Vec<String>,
  /// References of the motion banks that were not found, in lower case.
  pub missing_banks: Vec<String>,
  /// Motion banks, and the file of the model's partitions, that were found and do not read, and why.
  pub unread_files: BTreeMap<XrayLogicalPath, String>,
  pub vertices: usize,
  pub triangles: usize,
  /// Vertices of the source whose texture coordinates were not numbers and are now zero, or that had no normal and take
  /// that of their triangles.
  pub repaired_vertices: usize,
  /// Hit shapes of its bones.
  pub shapes: usize,
  /// Bones whose hit shape was left out, being of no kind the engine knows or describing no shape.
  pub skipped_shapes: Vec<String>,
  /// Bones whose mass and joint were left out, being of no kind the engine knows or no numbers.
  pub skipped_joints: Vec<String>,
  /// Clips, and the bones whose translation was left out of them because it is not a number.
  pub skipped_translations: BTreeMap<String, Vec<String>>,
}

impl ImportedModel {
  /// Writes the model's definitions but for its rig as LTX, over the rig named `rig`: its own under [`Self::name`], or
  /// that of another model.
  pub fn format_definitions(&self, rig: &str) -> String {
    let mut text: DefinitionText = DefinitionText::default();
    let definition: ModelDefinition = ModelDefinition {
      rig: (!self.rig.bones.is_empty()).then(|| rig.to_owned()),
      ..self.definition.clone()
    };

    definition.write(&self.name, &mut text);

    if let Some(clip_set) = &self.clip_set {
      clip_set.write(&self.name, &mut text);
    }

    text.into_string()
  }

  /// Writes the model's own rig as LTX, or returns `None` for a model without bones.
  pub fn format_rig(&self) -> Option<String> {
    let mut text: DefinitionText = DefinitionText::default();

    if self.rig.bones.is_empty() {
      return None;
    }

    self.rig.write(&self.name, &mut text);

    Some(text.into_string())
  }
}
