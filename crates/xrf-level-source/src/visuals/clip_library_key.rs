use xrf_model_definition::RigMask;

/// Clips of a glTF file as one definition plays them.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct ClipLibraryKey {
  /// Path of the file as the definition writes it.
  pub(crate) path: String,
  /// Name of the clip set, empty for a file that none describes.
  pub(crate) clip_set: String,
  /// Masks that the clips count in. Models of the same bones mostly have the same.
  pub(crate) masks: Vec<RigMask>,
}
