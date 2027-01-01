use xrf_renderer_core::ShaderStruct;

/// Uniform by which the scene pass reads the water's every-pixel rays (`WaterRays`, `common/water_rays`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "WaterRaysFrame")]
pub(crate) struct WaterRaysUniform {
  /// Longest trace of a ray, in metres.
  pub trace_distance: f32,
  /// Share of the sky's picture the water reflects where a ray meets nothing (`WaterUniform::reflection`).
  pub sky_share: f32,
  /// Frame the rays were written on, whose low half each record holds.
  pub frame: u32,
}
