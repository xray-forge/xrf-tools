use crate::feature::effects::translucency::translucency_pass::TranslucencyPass;
use crate::frame::targets::view_targets::ViewTargets;

/// Depth test and write of a G-buffer pipeline; depth is reversed.
#[derive(Clone, Copy)]
pub(in crate::feature::scene::statics::gbuffer) struct GBufferDepthTest {
  is_written: bool,
  compare: wgpu::CompareFunction,
  bias: wgpu::DepthBiasState,
}

impl GBufferDepthTest {
  /// Keeps and writes the nearest surface's depth.
  pub(super) const NEAREST: Self = Self {
    is_written: true,
    compare: wgpu::CompareFunction::Greater,
    bias: wgpu::DepthBiasState {
      constant: 0,
      slope_scale: 0.0,
      clamp: 0.0,
    },
  };
  /// Shades only where the depth equals the one an earlier draw kept, and writes none.
  pub(super) const KEPT: Self = Self {
    is_written: false,
    compare: wgpu::CompareFunction::Equal,
    ..Self::NEAREST
  };
  /// Pulls a translucent surface towards the eye, so glass laid on a wall wins.
  pub(super) const PULLED: Self = Self {
    is_written: true,
    compare: wgpu::CompareFunction::GreaterEqual,
    bias: TranslucencyPass::DEPTH_BIAS,
  };

  pub(super) fn to_state(self) -> wgpu::DepthStencilState {
    wgpu::DepthStencilState {
      format: ViewTargets::DEPTH,
      depth_write_enabled: Some(self.is_written),
      depth_compare: Some(self.compare),
      stencil: Default::default(),
      bias: self.bias,
    }
  }
}
