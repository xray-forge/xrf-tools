use xrf_math::glam::Vec2;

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
  /// Whether the colour is linear light, which FSR accumulates through its reversible tonemap.
  pub is_hdr: bool,
}
