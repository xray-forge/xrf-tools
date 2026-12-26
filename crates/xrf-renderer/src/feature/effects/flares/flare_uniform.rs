use xrf_math::glam::Vec4;
use xrf_renderer_contract::RenderLensFlare;
use xrf_renderer_core::ShaderStruct;

use crate::feature::effects::flares::flare_frame::FlareFrame;

/// `Flares` uniform of `shaders/common/flares.wgsl`: the sun's direction and colour, and the lens flare's quads.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "Flares")]
#[expect(clippy::use_self, reason = "an array length in a field cannot name `Self`")]
pub(crate) struct FlareUniform {
  pub to_sun: Vec4,
  pub sun: Vec4,
  pub color: Vec4,
  pub gradient: Vec4,
  pub flares: [Vec4; FlareUniform::SLOTS],
}

impl FlareUniform {
  /// Most flares in `shaders/common/flares.wgsl`; a section with more draws its first ones.
  pub(crate) const SLOTS: usize = 16;

  /// Creates the uniform of the lens `flare` in one `frame`.
  pub(crate) fn new(flare: &RenderLensFlare, frame: FlareFrame) -> Self {
    let mut flares: [Vec4; Self::SLOTS] = [Vec4::ZERO; Self::SLOTS];

    for (slot, it) in flares.iter_mut().zip(&flare.flares) {
      *slot = Vec4::new(it.position, it.radius, it.opacity, 0.0);
    }

    Self {
      to_sun: frame.to_sun.extend(frame.delta),
      sun: frame.toward_sun.extend(frame.faded),
      color: frame.color.extend(0.0),
      gradient: flare
        .gradient
        .as_ref()
        .map_or(Vec4::ZERO, |it| Vec4::new(it.radius, it.opacity, 1.0, 0.0)),
      flares,
    }
  }
}
