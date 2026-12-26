use xrf_error::XrfResult;
use xrf_renderer_core::{PassParameters, PipelineSet, RasterContext};

use crate::feature::tracing::ray_guides::ray_guides_parameters::RayGuidesParameters;
use crate::pass::build::fullscreen_pipeline::create_fullscreen_pipeline_into;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::pass::view::view_binding::ViewBinding;

/// Writes the guides DLSS ray reconstruction reads beside the frame, at the frame's size (`RayGuides`).
pub(crate) struct RayGuidesPass {
  layout: wgpu::BindGroupLayout,
  view_layout: wgpu::BindGroupLayout,
  pipeline: PipelineSet<wgpu::RenderPipeline>,
}

impl RayGuidesPass {
  /// Share of the light around it that each surface reflects.
  pub(crate) const SPECULAR_ALBEDO: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
  /// World normal, with the linear roughness in the fourth channel.
  pub(crate) const NORMALS: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
  /// Distance the reflection ray and the indirect light's ray went, in metres.
  pub(crate) const HIT_DISTANCE: wgpu::TextureFormat = wgpu::TextureFormat::R16Float;
  /// Surface colour the frame lights with. Half floats, since eight bits cannot separate a dark leaf's linear channels.
  pub(crate) const DIFFUSE_ALBEDO: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

  /// # Errors
  ///
  /// Returns an error when the shader does not compose or compile.
  pub(crate) fn new(source: PipelineSource<'_>, view_layout: &wgpu::BindGroupLayout) -> XrfResult<Self> {
    let device: &wgpu::Device = source.device;

    let layout: wgpu::BindGroupLayout = RayGuidesParameters::create_layout(device);

    Ok(Self {
      pipeline: PipelineSet::new(source.cache, Self::create_pipeline(source, view_layout, &layout)?),
      view_layout: view_layout.clone(),
      layout,
    })
  }

  /// Rebuilds the pipelines after a shader library reload (`PipelineSet::refresh`), keeping the last ones when it
  /// fails.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) {
    if let Err(error) = self.pipeline.refresh(source.cache, || {
      Self::create_pipeline(source, &self.view_layout, &self.layout)
    }) {
      log::error!("Ray guides rejected, drawing with the last one: {error}");
    }
  }

  /// Writes the guides: the specular albedo, the normal with the reflections' roughness, the specular and diffuse hit
  /// distances, and the diffuse albedo.
  pub(crate) fn record(&self, context: &mut RasterContext<'_>, view: &ViewBinding, parameters: &RayGuidesParameters) {
    context.bind(parameters);

    let pass: &mut wgpu::RenderPass<'static> = context.get_pass();

    pass.set_pipeline(&self.pipeline);
    pass.set_bind_group(0, &view.bind_group, &[]);
    pass.draw(0..3, 0..1);
  }

  fn create_pipeline(
    source: PipelineSource<'_>,
    view_layout: &wgpu::BindGroupLayout,
    layout: &wgpu::BindGroupLayout,
  ) -> XrfResult<wgpu::RenderPipeline> {
    create_fullscreen_pipeline_into(
      source,
      "frame/ray_guides",
      "fs_ray_guides",
      &[Some(view_layout), Some(layout)],
      &[
        Some(Self::SPECULAR_ALBEDO.into()),
        Some(Self::NORMALS.into()),
        Some(Self::HIT_DISTANCE.into()),
        Some(Self::HIT_DISTANCE.into()),
        Some(Self::DIFFUSE_ALBEDO.into()),
      ],
    )
  }
}
