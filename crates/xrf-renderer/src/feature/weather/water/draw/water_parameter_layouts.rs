use xrf_renderer_core::PassParameters;

use crate::feature::weather::water::draw::water_depth_drawn_parameters::WaterDepthDrawnParameters;
use crate::feature::weather::water::draw::water_depth_parameters::WaterDepthParameters;
use crate::feature::weather::water::draw::water_surface_parameters::WaterSurfaceParameters;
use crate::feature::weather::water::reflection::water_reflection_parameters::WaterReflectionParameters;
use crate::feature::weather::water::refractive::refractive_water_parameters::RefractiveWaterParameters;

/// The water passes' own groups' layouts, made once: a pipeline made again on a reload keys the cache as the last did.
pub(crate) struct WaterParameterLayouts {
  pub engine: wgpu::BindGroupLayout,
  pub refractive: wgpu::BindGroupLayout,
  pub depth: wgpu::BindGroupLayout,
  pub depth_drawn: wgpu::BindGroupLayout,
  pub reflection: wgpu::BindGroupLayout,
}

impl WaterParameterLayouts {
  pub(crate) fn new(device: &wgpu::Device) -> Self {
    Self {
      engine: WaterSurfaceParameters::create_layout(device),
      refractive: RefractiveWaterParameters::create_layout(device),
      depth: WaterDepthParameters::create_layout(device),
      depth_drawn: WaterDepthDrawnParameters::create_layout(device),
      reflection: WaterReflectionParameters::create_layout(device),
    }
  }
}
