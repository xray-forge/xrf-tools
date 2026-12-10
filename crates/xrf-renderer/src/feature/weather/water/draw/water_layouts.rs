use xrf_renderer_core::PassParameters;

use crate::feature::tracing::scene_trace::requests::trace_request_parameters::TraceRequestParameters;
use crate::feature::weather::water::draw::water_depth_drawn_parameters::WaterDepthDrawnParameters;
use crate::feature::weather::water::draw::water_depth_parameters::WaterDepthParameters;
use crate::feature::weather::water::draw::water_surface_parameters::WaterSurfaceParameters;
use crate::feature::weather::water::reflection::water_reflection_parameters::WaterReflectionParameters;
use crate::feature::weather::water::refractive::refractive_water_parameters::RefractiveWaterParameters;

/// The layouts the water's pipelines bind, made once: a pipeline made again on a reload keys the cache as the last did.
pub(crate) struct WaterLayouts {
  /// The view's, the bindless textures' and the static draws', which every pipeline binds below its own.
  shared: [wgpu::BindGroupLayout; 3],
  /// The list the reflection leaves the rays the screen does not answer in.
  requests: wgpu::BindGroupLayout,
  pub engine: wgpu::BindGroupLayout,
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
      engine: WaterSurfaceParameters::create_layout(device),
      refractive: RefractiveWaterParameters::create_layout(device),
      depth: WaterDepthParameters::create_layout(device),
      depth_drawn: WaterDepthDrawnParameters::create_layout(device),
      reflection: WaterReflectionParameters::create_layout(device),
    }
  }

  /// What a pipeline whose own group is `own` binds, that group the fourth.
  pub(crate) fn list_with<'a>(&'a self, own: &'a wgpu::BindGroupLayout) -> [Option<&'a wgpu::BindGroupLayout>; 4] {
    let [view, textures, scene] = &self.shared;

    [Some(view), Some(textures), Some(scene), Some(own)]
  }

  /// What the reflection binds, its own group the fifth, past the request list it fills.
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

  /// What the reflection's resolve binds: the reflection's groups but for the request list.
  pub(crate) fn list_reflection_resolve(&self) -> [Option<&wgpu::BindGroupLayout>; 5] {
    let [view, textures, scene] = &self.shared;

    [Some(view), Some(textures), Some(scene), None, Some(&self.reflection)]
  }
}
