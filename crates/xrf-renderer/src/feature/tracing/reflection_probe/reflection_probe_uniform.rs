use xrf_math::glam;
use xrf_math::glam::Vec4;
use xrf_renderer_core::ShaderStruct;

/// Uniform that resolves one face of the reflection probe, `ReflectionProbe` in the shader.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "ReflectionProbe")]
pub(crate) struct ReflectionProbeUniform {
  /// Direction to the sun, in renderer space.
  pub to_sun: Vec4,
  /// Face index, the cube's texels a side, the G-buffer's texels a side, and the face's layer of the G-buffer arrays.
  pub face: Vec4,
}

impl ReflectionProbeUniform {
  /// Creates the uniform of `face` in a cube `size` texels a side, held in `layer` of G-buffer arrays `drawn` texels a
  /// side.
  pub(crate) fn new(to_sun: glam::Vec3, (face, layer): (u32, u32), (size, drawn): (u32, u32)) -> Self {
    Self {
      to_sun: to_sun.extend(0.0),
      face: Vec4::new(face as f32, size as f32, drawn as f32, layer as f32),
    }
  }
}
