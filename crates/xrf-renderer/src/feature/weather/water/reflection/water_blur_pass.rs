use xrf_error::XrfResult;
use xrf_renderer_core::{
  FrameGraph, GraphBufferAccess, GraphColorAttachment, GraphRuntime, GraphTexture, GraphTextureDescriptor,
  PassParameters, PipelineSet, UniformBinding,
};

use crate::feature::weather::water::reflection::water_blur_parameters::WaterBlurParameters;
use crate::feature::weather::water::reflection::water_blur_way::WaterBlurWay;
use crate::feature::weather::water::reflection::water_reflection::WaterReflection;
use crate::feature::weather::water::refractive::refractive_water_uniform::RefractiveWaterUniform;
use crate::pass::build::fullscreen_pipeline::create_fullscreen_pipeline;
use crate::pass::build::pipeline_source::PipelineSource;

/// Blurs the refractive water's reflection into half-size targets, one direction at a time. The water pass refreshes
/// this pass.
pub(crate) struct WaterBlurPass {
  /// Layout of the parameters, created once so that a rebuilt pipeline has the same cache key.
  layout: wgpu::BindGroupLayout,
  pipeline: PipelineSet<wgpu::RenderPipeline>,
  sampler: wgpu::Sampler,
}

impl WaterBlurPass {
  /// # Errors
  ///
  /// Returns an error when the shader does not compose or compile.
  pub(crate) fn new(source: PipelineSource<'_>) -> XrfResult<Self> {
    let device: &wgpu::Device = source.device;
    let layout: wgpu::BindGroupLayout = WaterBlurParameters::create_layout(device);

    Ok(Self {
      pipeline: PipelineSet::new(source.cache, Self::create_pipeline(source, &layout)?),
      layout,
      sampler: device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("water blur"),
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..Default::default()
      }),
    })
  }

  /// Rebuilds the pipeline after a shader library reload (`PipelineSet::refresh`).
  ///
  /// # Errors
  ///
  /// Returns an error when the shader does not compose or compile, keeping the last pipeline.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) -> XrfResult {
    self
      .pipeline
      .refresh(source.cache, || Self::create_pipeline(source, &self.layout))
  }

  /// Adds one direction of the blur and returns its target, a transient texture.
  ///
  /// It draws within the rectangles of `WaterBlurWay` by its indirect arguments; the rest of the target is cleared.
  pub(crate) fn add<'a>(
    &'a self,
    graph: &mut FrameGraph<'a>,
    runtime: &mut GraphRuntime,
    WaterBlurWay {
      name,
      source,
      size: (width, height),
      way,
      rects,
      args,
    }: WaterBlurWay,
    refractive: UniformBinding<RefractiveWaterUniform>,
  ) -> GraphTexture {
    let target: GraphTexture = graph.create_texture(GraphTextureDescriptor::new_2d(
      name,
      width,
      height,
      WaterReflection::FORMAT,
    ));
    let parameters: WaterBlurParameters<'a> = WaterBlurParameters {
      source,
      source_sampler: &self.sampler,
      refractive,
      blur: runtime.push_uniform(&way),
    };

    graph
      .add_raster_pass(name)
      .color(GraphColorAttachment::new(
        target,
        wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
      ))
      .parameters(&parameters)
      .buffer(args.buffer, GraphBufferAccess::Indirect)
      .record(move |context| {
        let buffer: &wgpu::Buffer = context.get_buffer(args.buffer);

        context.bind(&parameters);

        let pass: &mut wgpu::RenderPass<'static> = context.get_pass();

        pass.set_pipeline(&self.pipeline);

        for rect in &rects {
          pass.set_scissor_rect(rect.x.cast_unsigned(), rect.y.cast_unsigned(), rect.width, rect.height);
          pass.draw_indirect(buffer, 0);
        }
      });

    target
  }

  fn create_pipeline(source: PipelineSource<'_>, layout: &wgpu::BindGroupLayout) -> XrfResult<wgpu::RenderPipeline> {
    create_fullscreen_pipeline(
      source,
      "frame/water_blur",
      "fs_water_blur",
      &[Some(layout)],
      WaterReflection::FORMAT,
    )
  }
}
