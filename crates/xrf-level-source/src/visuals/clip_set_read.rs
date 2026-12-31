use xrf_gltf::GltfFile;
use xrf_model_definition::{ClipSetSource, RigMask};

/// Clip set that a model plays, to be read.
pub(crate) struct ClipSetRead<'a> {
  pub(crate) set: &'a ClipSetSource,
  /// Parts of the body that its clips can move alone.
  pub(crate) masks: &'a [RigMask],
  /// Whether it is of the model's own file, which is refused whole when a clip in it is.
  pub(crate) is_own: bool,
  /// The set's file, when it is read already.
  pub(crate) file: Option<GltfFile>,
}
