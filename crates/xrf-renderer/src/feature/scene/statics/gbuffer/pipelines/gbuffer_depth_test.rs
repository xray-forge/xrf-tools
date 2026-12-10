use crate::feature::effects::translucency::translucency_pass::TranslucencyPass;
use crate::frame::targets::view_targets::ViewTargets;

/// How a G-buffer pipeline tests and writes depth, which is reversed.
#[derive(Clone, Copy)]
pub(in crate::feature::scene::statics::gbuffer) struct GBufferDepthTest {
  is_written: bool,
  compare: wgpu::CompareFunction,
  bias: wgpu::DepthBiasState,
}

impl GBufferDepthTest {
  /// The nearest surface's depth written.
  pub(super) const NEAREST: Self = Self {
    is_written: true,
    compare: wgpu::CompareFunction::Greater,
    bias: wgpu::DepthBiasState {
      constant: 0,
      slope_scale: 0.0,
      clamp: 0.0,
    },
  };
  /// Shaded only where its depth is the one an earlier draw kept, writing none.
  pub(super) const KEPT: Self = Self {
    is_written: false,
    compare: wgpu::CompareFunction::Equal,
    ..Self::NEAREST
  };
  /// A translucent surface's, pulled towards the eye as it is drawn, so glass laid on a wall wins.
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
