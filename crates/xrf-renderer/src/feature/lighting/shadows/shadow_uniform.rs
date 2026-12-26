use xrf_math::glam::{Mat4, UVec4, Vec4};
use xrf_renderer_core::ShaderStruct;

/// The sun's cascades as `shaders/common/sun_shadow.wgsl` declares them: their matrices, texels, and filter, offset and
/// blend settings.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "Shadows")]
pub(crate) struct ShadowUniform {
  /// Renderer space to each cascade's clip space, as its map was last drawn.
  pub matrices: [Mat4; 4],
  /// Metres across one texel of each cascade's map.
  pub texels: Vec4,
  /// xyz: direction the camera looks in, along which the last cascade fades out.
  pub forward: Vec4,
  pub count: u32,
  pub filter_reach: u32,
  pub resolution: f32,
  pub bias: f32,
  /// Band at each cascade's edge that blends into the next, as a share of its map.
  pub blends: Vec4,
  /// Map layer of each cascade's translucent casters, at the fit the map was last drawn at; `NO_LAYER` when none land
  /// in it this frame.
  pub translucent_layers: UVec4,
  /// Share of the sun a translucent caster takes.
  pub translucent_strength: f32,
  /// Share of the sun the trees' leaves take.
  pub foliage_strength: f32,
  pub _pad: [u32; 2],
}

impl ShadowUniform {
  /// Marks a cascade without a translucent layer, as `common/sun_shadow.wgsl` names it.
  pub(crate) const NO_LAYER: u32 = u32::MAX;
}

impl Default for ShadowUniform {
  fn default() -> Self {
    Self {
      matrices: [Mat4::IDENTITY; 4],
      texels: Vec4::ZERO,
      forward: Vec4::ZERO,
      count: 0,
      filter_reach: 0,
      resolution: 1.0,
      bias: 0.0,
      blends: Vec4::ZERO,
      translucent_layers: UVec4::splat(Self::NO_LAYER),
      translucent_strength: 0.0,
      foliage_strength: 0.0,
      _pad: [0; 2],
    }
  }
}
