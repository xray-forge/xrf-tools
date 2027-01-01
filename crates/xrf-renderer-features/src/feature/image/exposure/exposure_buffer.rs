use xrf_renderer_core::ShaderStruct;

use crate::feature::image::exposure::exposure_feature::ExposureFeature;

/// GPU buffer of the exposure: its state (`ExposureState`), then the luminance of each cell.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
pub(crate) struct ExposureBuffer {
  pub adapted: f32,
  pub used: f32,
  pub key: f32,
  pub bright: f32,
  pub cells: [f32; (ExposureFeature::CELLS * ExposureFeature::CELLS) as usize],
}
