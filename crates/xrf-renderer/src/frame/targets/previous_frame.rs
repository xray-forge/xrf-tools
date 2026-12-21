use crate::frame::targets::view_targets::ViewTargets;

/// The scene and depth a view drew its last frame into, the scene as it stood before the sun shafts. The two are the
/// view's own targets, traded each frame for the ones it draws into next, so keeping a frame copies nothing.
pub(crate) struct PreviousFrame {
  pub scene: wgpu::TextureView,
  pub depth: wgpu::TextureView,
  /// Whether the two hold the last frame, none of it across a cut.
  pub is_valid: bool,
}

impl PreviousFrame {
  /// Targets of the view's `size`, holding no frame yet.
  pub(crate) fn new(device: &wgpu::Device, size: (u32, u32)) -> Self {
    Self {
      scene: ViewTargets::create_scene(device, size),
      depth: ViewTargets::create_depth(device, size),
      is_valid: false,
    }
  }
}
