use xrf_renderer_core::Span;

/// Bone arena rows of a spawned object: this frame's and last frame's matrices when skinned, three rows a bone, then
/// last frame's transform as three rows when movable.
#[derive(Debug)]
pub(crate) struct StaticObjectBones {
  pub rows: Span,
  /// Bones in each frame's matrices; zero for a rigid object.
  pub count: u32,
}
