use xrf_renderer_core::ShaderStruct;

/// Exposure state read by the tonemapping passes.
///
/// It holds the adapted scale and the scale of the last frame's tonemap, which reads of that frame's colour invert.
/// Under linear lighting it also holds the log2 of the exposed key, the windowed average of the land without the sky,
/// at which display transforms are anchored (`DisplayMode::get_anchor_stops`), and the log2 of the exposed bright end
/// (`ExposureHistogramUniform::BRIGHT_SHARE` of the frame lies below it), which limits their lift.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "Exposure")]
pub(crate) struct ExposureState {
  pub adapted: f32,
  pub used: f32,
  pub key: f32,
  pub bright: f32,
}
