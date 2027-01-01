use xrf_math::glam::Vec4;
use xrf_renderer_contract::{RenderLightningGlow, RenderLightningStrike};
use xrf_renderer_core::ShaderStruct;

/// `LightningStrike` uniform of `shaders/frame/lightning.wgsl`: the strike's placement and its glows.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "LightningStrike")]
pub(crate) struct LightningStrikeUniform {
  pub axes: [Vec4; 3],
  pub position: Vec4,
  pub shift: Vec4,
  pub top: Vec4,
  pub top_extent: Vec4,
  pub center: Vec4,
  pub center_extent: Vec4,
}

impl LightningStrikeUniform {
  pub(crate) fn new(strike: &RenderLightningStrike) -> Self {
    let extent = |glow: &RenderLightningGlow| Vec4::new(glow.extent[0], glow.extent[1], glow.opacity, 0.0);

    Self {
      axes: strike.axes.map(|axis| axis.extend(0.0)),
      position: strike.position.extend(1.0),
      shift: Vec4::new(strike.shift, 0.0, 0.0, 0.0),
      top: strike.top.position.extend(1.0),
      top_extent: extent(&strike.top),
      center: strike.center.position.extend(1.0),
      center_extent: extent(&strike.center),
    }
  }
}
