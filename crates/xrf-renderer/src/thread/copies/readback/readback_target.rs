use xrf_renderer_core::GraphTexture;

use crate::frame::jitter_guard::JitterGuard;
use crate::view::record::scene_output::SceneOutput;

/// View target that a readback can copy beside the finished frame.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ReadbackTarget {
  /// Depth, which gives a level map tile its coverage.
  Depth,
  /// G-buffer material target, whose alpha holds the G-buffer flags.
  Material,
}

impl ReadbackTarget {
  /// Returns the target's texture from the view's `output`.
  pub(crate) fn get_texture(self, output: &SceneOutput) -> GraphTexture {
    match self {
      Self::Depth => output.targets.depth,
      Self::Material => output.targets.material,
    }
  }

  /// Returns the jitter guard tag that allows reading the target.
  pub(crate) fn get_jitter_tag(self) -> &'static str {
    match self {
      Self::Depth => JitterGuard::READS_DEPTH,
      Self::Material => JitterGuard::READS_MATERIAL,
    }
  }

  /// Returns the texture aspect to copy.
  pub(crate) fn get_aspect(self) -> wgpu::TextureAspect {
    match self {
      Self::Depth => wgpu::TextureAspect::DepthOnly,
      Self::Material => wgpu::TextureAspect::All,
    }
  }
}
