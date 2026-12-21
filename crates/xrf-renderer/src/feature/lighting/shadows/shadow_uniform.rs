use xrf_math::glam::{Mat4, UVec4, Vec4};
use xrf_renderer_core::ShaderStruct;

/// The sun's cascades as `shaders/common/sun_shadow.wgsl` declares them: each map's matrix as it was drawn, its texel,
/// and how the lookup filters, offsets and blends.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "Shadows")]
pub(crate) struct ShadowUniform {
  /// Renderer space into each cascade's clip space, as its map was last drawn.
  pub matrices: [Mat4; 4],
  /// Metres one texel of each cascade's map is across.
  pub texels: Vec4,
  /// xyz: where the camera looks, which the last cascade fades out towards.
  pub forward: Vec4,
  pub count: u32,
  pub filter_reach: u32,
  pub resolution: f32,
  pub bias: f32,
  /// The share of each cascade's map from its edge over which it blends into the next.
  pub blends: Vec4,
  /// The layer of the static layers holding what stands still in each cascade's map at the fit the map was last drawn
  /// at, `NO_LAYER` where none does.
  pub static_layers: UVec4,
  /// The layer of the maps holding each cascade's translucent casters at the fit the map was last drawn at, `NO_LAYER`
  /// where none land in it this frame.
  pub translucent_layers: UVec4,
  /// The share of the sun a translucent caster takes.
  pub translucent_strength: f32,
  pub _pad: [u32; 3],
}

impl ShadowUniform {
  /// A cascade with no static or no translucent layer to read, as `common/sun_shadow.wgsl` names it.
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
      static_layers: UVec4::splat(Self::NO_LAYER),
      translucent_layers: UVec4::splat(Self::NO_LAYER),
      translucent_strength: 0.0,
      _pad: [0; 3],
    }
  }
}
