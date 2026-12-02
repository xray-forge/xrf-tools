use xrf_renderer_core::ShaderStruct;

use crate::feature::image::exposure::exposure_feature::ExposureFeature;

/// The exposure's buffer as its pass adapts it: its state (`ExposureState`: the scale the tonemap multiplies by, the
/// scale the last frame's used, what linear lighting's histogram metered), then each cell's luminance.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
pub(crate) struct ExposureBuffer {
  pub adapted: f32,
  pub used: f32,
  pub key: f32,
  pub bright: f32,
  pub cells: [f32; (ExposureFeature::CELLS * ExposureFeature::CELLS) as usize],
}
