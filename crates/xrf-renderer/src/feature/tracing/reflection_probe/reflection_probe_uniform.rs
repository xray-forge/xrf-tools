use xrf_math::glam::{UVec4, Vec4};
use xrf_renderer_core::ShaderStruct;

/// Uniform that resolves one face of the reflection probe, or a band of it, `ReflectionProbe` in the shader.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "ReflectionProbe")]
pub(crate) struct ReflectionProbeUniform {
  /// Direction to the sun, in renderer space.
  pub to_sun: Vec4,
  /// Face index, the cube's texels a side, the G-buffer's texels a side, and the face's layer of the G-buffer arrays.
  pub face: Vec4,
  /// First column and row resolved, and the columns and rows.
  pub region: UVec4,
}
