use xrf_error::XrfResult;
use xrf_renderer_core::{PassParameters, PipelineSet, RasterContext};

use crate::feature::scene::statics::quad_overdraw::quad_overdraw_parameters::QuadOverdrawParameters;
use crate::frame::targets::view_targets::ViewTargets;
use crate::pass::build::fullscreen_pipeline::create_fullscreen_pipeline;
use crate::pass::build::pipeline_source::PipelineSource;

/// Writes over the light target, for the quad overdraw's debug view, how many triangles each pixel's 2 by 2 quad sees
/// in the static scene's G-buffer; the present shows it in place of the frame.
pub(crate) struct QuadOverdrawPass {
  layout: wgpu::BindGroupLayout,
  pipeline: PipelineSet<wgpu::RenderPipeline>,
}

impl QuadOverdrawPass {
  /// What the triangle ids are written as: a word a pixel, nought where no static surface is drawn.
  pub(crate) const TRIANGLE_IDS: wgpu::TextureFormat = wgpu::TextureFormat::R32Uint;

  /// # Errors
  ///
  /// Returns an error when the shader does not compose or compile.
  pub(crate) fn new(source: PipelineSource<'_>) -> XrfResult<Self> {
    let layout: wgpu::BindGroupLayout = QuadOverdrawParameters::create_layout(source.device);

    Ok(Self {
      pipeline: PipelineSet::new(source.cache, Self::create_pipeline(source, &layout)?),
      layout,
    })
  }

  /// Makes its pipeline again where the shader library was reloaded since (`PipelineSet::refresh`), keeping the last
  /// one where a reload is refused.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) {
    if let Err(error) = self
      .pipeline
      .refresh(source.cache, || Self::create_pipeline(source, &self.layout))
    {
      log::error!("Quad overdraw view rejected, drawing with the last: {error}");
    }
  }

  /// Writes every pixel of the light target the pass draws into.
  pub(crate) fn record(&self, context: &mut RasterContext<'_>, parameters: &QuadOverdrawParameters) {
    context.bind(parameters);

    let pass: &mut wgpu::RenderPass<'static> = context.get_pass();

    pass.set_pipeline(&self.pipeline);
    pass.draw(0..3, 0..1);
  }

  fn create_pipeline(source: PipelineSource<'_>, layout: &wgpu::BindGroupLayout) -> XrfResult<wgpu::RenderPipeline> {
    create_fullscreen_pipeline(
      source,
      "static/quad_overdraw",
      "fs_quad_overdraw",
      &[Some(layout)],
      ViewTargets::LIGHT,
    )
  }
}
