use xrf_math::glam::{Mat4, Vec2};

use crate::pass::view::first_person_lens::FirstPersonLens;

/// Dispatch parameters of one FSR frame, from `render` drawn texels to `display` viewport pixels.
///
/// `jitter` and `previous_jitter` are sample offsets from the texel centres, this frame's and the last's.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct FsrDispatch {
  pub render: (u32, u32),
  pub display: (u32, u32),
  pub jitter: Vec2,
  pub previous_jitter: Vec2,
  pub phases: u32,
  /// Frames since the last reset, zero on the first.
  pub frame_index: u32,
  /// View matrix of the last frame; this frame's on the first.
  pub previous_view: Mat4,
  /// Lens of the first-person places, if any are drawn.
  pub first_person: Option<FirstPersonLens>,
  /// Whether the colour is linear light, which FSR accumulates through its reversible tonemap.
  pub is_hdr: bool,
}
