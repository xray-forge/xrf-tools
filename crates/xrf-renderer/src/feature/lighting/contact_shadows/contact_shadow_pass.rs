use xrf_error::XrfResult;
use xrf_renderer_core::{PassParameters, PipelineSet, RasterContext};

use crate::feature::lighting::contact_shadows::contact_shadow_parameters::ContactShadowParameters;
use crate::pass::build::fullscreen_pipeline::create_fullscreen_pipeline;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::pass::view::view_binding::ViewBinding;
use crate::scene::texture::texel::create_texel;

/// Marches a ray towards the sun over the frame's depth from every drawn pixel, or from one of each two by two at half
/// size.
///
/// It writes the sunlight kept and the distance along the view, which the sun's pass upsamples by depth.
pub(crate) struct ContactShadowPass {
  layout: wgpu::BindGroupLayout,
  view_layout: wgpu::BindGroupLayout,
  pipeline: PipelineSet<wgpu::RenderPipeline>,
  /// One lit texel, which the sun reads while no contact shadow is drawn.
  lit: wgpu::TextureView,
}

impl ContactShadowPass {
  /// Format of a marched pixel: the sunlight kept, from zero to one, then the distance along the view.
  pub(crate) const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rg16Float;

  /// Texel of the stand-in: fully lit, at the largest half float.
  const LIT: [u16; 2] = [0x3c00, 0x7bff];

  /// # Errors
  ///
  /// Returns an error when the shader does not compose or compile.
  pub(crate) fn new(
    queue: &wgpu::Queue,
    source: PipelineSource<'_>,
    view_layout: &wgpu::BindGroupLayout,
  ) -> XrfResult<Self> {
    let device: &wgpu::Device = source.device;

    let layout: wgpu::BindGroupLayout = ContactShadowParameters::create_layout(device);
    let lit: wgpu::TextureView = create_texel(
      device,
      queue,
      "contact shadows lit",
      Self::FORMAT,
      bytemuck::cast_slice(&Self::LIT),
    );

    Ok(Self {
      pipeline: PipelineSet::new(source.cache, Self::create_pipeline(source, view_layout, &layout)?),
      view_layout: view_layout.clone(),
      lit,
      layout,
    })
  }

  /// Rebuilds the pipelines after a shader library reload (`PipelineSet::refresh`), keeping the last ones when the
  /// rebuild fails.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) {
    if let Err(error) = self.pipeline.refresh(source.cache, || {
      Self::create_pipeline(source, &self.view_layout, &self.layout)
    }) {
      log::error!("Contact shadows rejected, marching with the last ones: {error}");
    }
  }

  /// Returns the lit texel the sun reads while no contact shadow is drawn.
  pub(crate) fn get_lit(&self) -> &wgpu::TextureView {
    &self.lit
  }

  /// Marches the frame's pixels into the pass's target.
  pub(crate) fn record(
    &self,
    context: &mut RasterContext<'_>,
    view: &ViewBinding,
    parameters: &ContactShadowParameters,
  ) {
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
    create_fullscreen_pipeline(
      source,
      "frame/contact_shadows",
      "fs_contact_shadows",
      &[Some(view_layout), Some(layout)],
      Self::FORMAT,
    )
  }
}
