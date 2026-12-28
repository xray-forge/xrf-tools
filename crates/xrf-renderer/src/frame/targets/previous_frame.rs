use crate::frame::targets::view_targets::ViewTargets;

/// Scene and depth of a view's previous frame, the scene as it was before the volumetric light.
///
/// They are swapped with the view's current targets each frame, so nothing is copied.
pub(crate) struct PreviousFrame {
  pub scene: wgpu::TextureView,
  pub depth: wgpu::TextureView,
  /// Whether the targets hold the previous frame; false after a camera cut.
  pub is_valid: bool,
}

impl PreviousFrame {
  /// Creates targets of the view's `size` that hold no frame yet.
  pub(crate) fn new(device: &wgpu::Device, size: (u32, u32)) -> Self {
    Self {
      scene: ViewTargets::create_scene(device, size),
      depth: ViewTargets::create_depth(device, size),
      is_valid: false,
    }
  }
}
