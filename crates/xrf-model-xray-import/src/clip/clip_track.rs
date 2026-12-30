use xrf_gltf::json::{Index, Node};

/// Bone that the motions of a bank move.
pub(crate) struct ClipTrack {
  /// Name of the bone.
  pub(crate) bone: String,
  pub(crate) node: Index<Node>,
  /// Which of a motion's key runs moves the bone.
  pub(crate) run: usize,
}
