use xrf_math::glam::Mat4;

/// Per-frame inputs of the occlusion search: projection, target size, noise frame and histories.
#[derive(Clone, Copy, Debug)]
pub(crate) struct VbaoFrame {
  pub projection: Mat4,
  /// Width and height of the search target.
  pub size: (u32, u32),
  pub frame: u32,
  /// Whether the occlusion's history holds a valid frame.
  pub has_history: bool,
  /// Whether the indirect light's history holds a valid frame.
  pub has_light_history: bool,
}
