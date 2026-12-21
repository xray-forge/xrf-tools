use xrf_renderer_core::Span;

/// A spawned object's bone arena rows: this and last frame's matrices, three rows per bone, when skinned; then, when
/// movable, last frame's transform as three more rows.
#[derive(Debug)]
pub(crate) struct StaticObjectBones {
  pub rows: Span,
  /// The bones each frame's matrices hold: none for a rigid object.
  pub count: u32,
}
