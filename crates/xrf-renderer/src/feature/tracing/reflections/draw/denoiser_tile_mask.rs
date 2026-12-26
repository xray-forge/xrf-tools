use crate::feature::tracing::reflections::draw::reflection_pass::ReflectionPass;
use crate::feature::tracing::reflections::trace::reflection_trace::ReflectionTrace;

/// Tile masks of the reflection denoiser, one per size its stages draw at (`common/denoiser_tiles`).
///
/// A mask is a depth target in which a quad per listed tile marks the texels its traced pixels reach. A stage's
/// full-screen triangle is depth tested against it, so every other texel is rejected before it shades and keeps the
/// target's clear value.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum DenoiserTileMask {
  /// Traced size: the guide, reproject, prefilter and resolve stages.
  Traced,
  /// Size of the eighth-size average.
  Average,
  /// Size of the frame: the upscale stage.
  Frame,
}

impl DenoiserTileMask {
  /// Depth-only format, written by the tiles' quads and tested by the stages.
  pub(crate) const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth16Unorm;

  /// Returns the vertex entry point that draws a listed tile's quad into it.
  pub(crate) const fn get_vertex_entry(self) -> &'static str {
    match self {
      Self::Traced => "vs_traced_tiles",
      Self::Average => "vs_average_tiles",
      Self::Frame => "vs_frame_tiles",
    }
  }

  /// Returns the name of the pass that marks it.
  pub(crate) const fn get_pass(self) -> &'static str {
    match self {
      Self::Traced => ReflectionTrace::TILE_MASK_PASS,
      Self::Average => ReflectionTrace::AVERAGE_TILE_MASK_PASS,
      Self::Frame => ReflectionTrace::FRAME_TILE_MASK_PASS,
    }
  }

  /// Returns the label of its target.
  pub(crate) const fn get_label(self) -> &'static str {
    match self {
      Self::Traced => "reflections tile mask",
      Self::Average => "reflections average tile mask",
      Self::Frame => "reflections frame tile mask",
    }
  }

  /// Returns its size for a trace of `traced` pixels in a `frame`.
  pub(crate) fn get_size(self, traced: (u32, u32), frame: (u32, u32)) -> (u32, u32) {
    let ratio: u32 = ReflectionPass::AVERAGE_RATIO;

    match self {
      Self::Traced => traced,
      Self::Average => (traced.0.div_ceil(ratio), traced.1.div_ceil(ratio)),
      Self::Frame => frame,
    }
  }
}
