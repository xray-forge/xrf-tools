use xrf_gltf::json::{Index, Node};

/// Bone that the motions of a bank move.
pub(crate) struct ClipTrack {
  /// Name of the bone.
  pub(crate) bone: String,
  pub(crate) node: Index<Node>,
  /// Index of the motion's key run that moves the bone.
  pub(crate) run: usize,
}
