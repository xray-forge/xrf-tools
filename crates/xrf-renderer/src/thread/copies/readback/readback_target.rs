use xrf_renderer_core::GraphTexture;

use crate::frame::jitter_guard::JitterGuard;
use crate::view::record::scene_output::SceneOutput;

/// One of a view's own targets a readback copies beside its finished frame, taken as drawn, for a tool.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ReadbackTarget {
  /// The depth, whose coverage cuts a level map's tile.
  Depth,
  /// The G-buffer's material target, whose alpha holds the G-buffer flags.
  Material,
}

impl ReadbackTarget {
  /// The view's texture it names among those `output` left.
  pub(crate) fn get_texture(self, output: &SceneOutput) -> GraphTexture {
    match self {
      Self::Depth => output.targets.depth,
      Self::Material => output.targets.material,
    }
  }

  /// The tag the jitter guard knows a read of it by.
  pub(crate) fn get_jitter_tag(self) -> &'static str {
    match self {
      Self::Depth => JitterGuard::READS_DEPTH,
      Self::Material => JitterGuard::READS_MATERIAL,
    }
  }

  /// The part of its texture a copy takes.
  pub(crate) fn get_aspect(self) -> wgpu::TextureAspect {
    match self {
      Self::Depth => wgpu::TextureAspect::DepthOnly,
      Self::Material => wgpu::TextureAspect::All,
    }
  }
}
