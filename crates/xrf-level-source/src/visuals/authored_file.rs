use xrf_model_definition::MaterialRemap;

/// glTF file that a visual is drawn from, and how the visual differs from it.
#[derive(Default)]
pub(crate) struct AuthoredFile {
  /// Path as a definition writes it, or that of the file found by the visual's own name.
  pub(crate) path: String,
  /// Materials drawn in place of those in the file.
  pub(crate) material_remaps: Vec<MaterialRemap>,
  /// Name of the rig of its bones, from which its clips take their masks.
  pub(crate) rig: Option<String>,
  /// Clip sets it plays, as its definition names them.
  pub(crate) clip_sets: Vec<String>,
}
