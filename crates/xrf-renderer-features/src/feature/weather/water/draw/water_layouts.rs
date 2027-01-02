use xrf_renderer_core::PassParameters;

use crate::feature::tracing::scene_trace::requests::trace_request_parameters::TraceRequestParameters;
use crate::feature::weather::water::draw::water_depth_drawn_parameters::WaterDepthDrawnParameters;
use crate::feature::weather::water::draw::water_depth_parameters::WaterDepthParameters;
use crate::feature::weather::water::draw::water_surface_parameters::WaterSurfaceParameters;
use crate::feature::weather::water::reflection::water_reflection_parameters::WaterReflectionParameters;
use crate::feature::weather::water::refractive::refractive_water_parameters::RefractiveWaterParameters;

/// Bind group layouts of the water's pipelines, created once so that a rebuilt pipeline has the same cache key.
pub(crate) struct WaterLayouts {
  /// Layouts of the view, the bindless textures and the static draws, which every pipeline binds first.
  shared: [wgpu::BindGroupLayout; 3],
  /// Layout of the list of rays that the reflection leaves to the scene trace.
  requests: wgpu::BindGroupLayout,
  pub sky_reflection: wgpu::BindGroupLayout,
  pub refractive: wgpu::BindGroupLayout,
  pub depth: wgpu::BindGroupLayout,
  pub depth_drawn: wgpu::BindGroupLayout,
  reflection: wgpu::BindGroupLayout,
}

impl WaterLayouts {
  pub(crate) fn new(device: &wgpu::Device, [view, scene, textures]: [&wgpu::BindGroupLayout; 3]) -> Self {
    Self {
      shared: [view.clone(), textures.clone(), scene.clone()],
      requests: TraceRequestParameters::create_layout(device),
      sky_reflection: WaterSurfaceParameters::create_layout(device),
      refractive: RefractiveWaterParameters::create_layout(device),
      depth: WaterDepthParameters::create_layout(device),
      depth_drawn: WaterDepthDrawnParameters::create_layout(device),
      reflection: WaterReflectionParameters::create_layout(device),
    }
  }

  /// Returns the layouts of a pipeline whose `own` group is the fourth.
  pub(crate) fn list_with<'a>(&'a self, own: &'a wgpu::BindGroupLayout) -> [Option<&'a wgpu::BindGroupLayout>; 4] {
    let [view, textures, scene] = &self.shared;

    [Some(view), Some(textures), Some(scene), Some(own)]
  }

  /// Returns the layouts of the reflection, whose own group is the fifth, after the request list.
  pub(crate) fn list_reflection(&self) -> [Option<&wgpu::BindGroupLayout>; 5] {
    let [view, textures, scene] = &self.shared;

    [
      Some(view),
      Some(textures),
      Some(scene),
      Some(&self.requests),
      Some(&self.reflection),
    ]
  }

  /// Returns the layouts of the reflection's resolve: those of the reflection without the request list.
  pub(crate) fn list_reflection_resolve(&self) -> [Option<&wgpu::BindGroupLayout>; 5] {
    let [view, textures, scene] = &self.shared;

    [Some(view), Some(textures), Some(scene), None, Some(&self.reflection)]
  }
}
