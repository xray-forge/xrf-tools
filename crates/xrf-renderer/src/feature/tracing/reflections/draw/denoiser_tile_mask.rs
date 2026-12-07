use crate::feature::tracing::reflections::draw::reflection_pass::ReflectionPass;
use crate::feature::tracing::reflections::trace::reflection_trace::ReflectionTrace;

/// The reflection denoiser's tile masks, one a size its stages draw at: a depth target cleared to none, into which a
/// quad for each tile the trace listed marks the texels its traced pixels reach (`common/denoiser_tiles`). A stage's
/// full-screen triangle is depth tested against its size's mask, so early depth testing rejects every texel no listed
/// tile reaches before it shades, and the texel keeps what its target was cleared to.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum DenoiserTileMask {
  /// At the traced size: the guide's, reproject's, prefilter's and resolve's.
  Traced,
  /// At the eighth-size average's.
  Average,
  /// At the frame's size: the upscale's.
  Frame,
}

impl DenoiserTileMask {
  /// Depth alone, which the tiles' quads write and the stages test.
  pub(crate) const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth16Unorm;

  /// The vertex entry point drawing a listed tile's quad into it.
  pub(crate) const fn get_vertex_entry(self) -> &'static str {
    match self {
      Self::Traced => "vs_traced_tiles",
      Self::Average => "vs_average_tiles",
      Self::Frame => "vs_frame_tiles",
    }
  }

  /// The pass marking it.
  pub(crate) const fn get_pass(self) -> &'static str {
    match self {
      Self::Traced => ReflectionTrace::TILE_MASK_PASS,
      Self::Average => ReflectionTrace::AVERAGE_TILE_MASK_PASS,
      Self::Frame => ReflectionTrace::FRAME_TILE_MASK_PASS,
    }
  }

  /// The label of its target.
  pub(crate) const fn get_label(self) -> &'static str {
    match self {
      Self::Traced => "reflections tile mask",
      Self::Average => "reflections average tile mask",
      Self::Frame => "reflections frame tile mask",
    }
  }

  /// Its size over a trace of `traced` pixels in a frame of `frame`.
  pub(crate) fn get_size(self, traced: (u32, u32), frame: (u32, u32)) -> (u32, u32) {
    let ratio: u32 = ReflectionPass::AVERAGE_RATIO;

    match self {
      Self::Traced => traced,
      Self::Average => (traced.0.div_ceil(ratio), traced.1.div_ceil(ratio)),
      Self::Frame => frame,
    }
  }
}
