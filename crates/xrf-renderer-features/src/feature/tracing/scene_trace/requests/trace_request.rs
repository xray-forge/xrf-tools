use xrf_math::glam::UVec2;
use xrf_renderer_core::ShaderStruct;

/// Reflection ray the screen left unanswered, for the scene pass to trace against the level's geometry.
///
/// Packed into ten words, since a frame-sized list is one of the frame's largest buffers.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "TraceRequest")]
pub(crate) struct TraceRequest {
  /// Start of the ray, in renderer space.
  pub origin: [f32; 3],
  /// Reach of the ray, then the length of the screen's answer where that holds most, as half floats.
  pub reach: u32,
  /// Screen's answer as four half floats: its colour weighted by its share, then the share.
  pub screen: UVec2,
  /// Width of the cone at the ray's start and its spread, as half floats.
  pub cone: u32,
  /// Direction, octahedral, as two snorm halves.
  pub toward: u32,
  /// Traced pixel, `x` in the low half and `y` in the high.
  pub pixel: u32,
  /// End reason of the pixel when the ray meets something.
  pub hit_end: u32,
}

impl TraceRequest {
  /// Words the head starts a frame with: the request count, then the scene pass's dispatch (x, y, z). The dispatch has
  /// one workgroup more than the requests need, so the scene pass always updates the wait.
  pub(crate) const HEAD: [u32; 4] = [0, 1, 1, 1];
  /// Words of the head: those of `HEAD`, then the wait that stretches its pixels' turns, kept from the last frame.
  pub(crate) const HEAD_WORDS: usize = Self::HEAD.len() + 1;
  /// Byte offset of the wait in the head.
  pub(crate) const HEAD_WAIT_OFFSET: u64 = (Self::HEAD.len() * size_of::<u32>()) as u64;
  /// Byte offset of the scene pass's dispatch in the head.
  pub(crate) const HEAD_DISPATCH_OFFSET: u64 = size_of::<u32>() as u64;
  /// Bytes of an indirect dispatch's arguments.
  pub(crate) const DISPATCH_BYTES: u64 = size_of::<wgpu::util::DispatchIndirectArgs>() as u64;

  /// Requests traced by a workgroup of the scene pass.
  pub(crate) const WORKGROUP: u32 = 64;
}
