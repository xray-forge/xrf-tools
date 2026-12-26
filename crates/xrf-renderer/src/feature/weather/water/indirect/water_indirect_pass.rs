use xrf_error::XrfResult;
use xrf_renderer_core::{
  BufferInit, FrameGraph, GraphBufferAccess, GraphBufferDescriptor, GraphColorAttachment, GraphTexture,
  GraphTextureDescriptor, PassParameters, PipelineSet,
};

use crate::feature::weather::water::indirect::water_indirect_args::WaterIndirectArgs;
use crate::feature::weather::water::indirect::water_scene_copy_parameters::WaterSceneCopyParameters;
use crate::frame::targets::view_target_handles::ViewTargetHandles;
use crate::frame::targets::view_targets::ViewTargets;
use crate::pass::build::fullscreen_pipeline::create_fullscreen_pipeline;
use crate::pass::build::pipeline_source::PipelineSource;

/// Creates the frame's `WaterIndirectArgs`, and copies the frame before the water by them when only the water reads
/// that copy.
///
/// Water that nearer surfaces hide completely costs no copy or blur, in the same frame. The water pass refreshes this
/// pass.
pub(crate) struct WaterIndirectPass {
  /// Layout of the copy's parameters, created once so that a rebuilt pipeline has the same cache key.
  layout: wgpu::BindGroupLayout,
  copy_pipeline: PipelineSet<wgpu::RenderPipeline>,
  /// Source of the reset arguments (`WaterIndirectArgs::RESET`), copied every frame.
  reset: wgpu::Buffer,
}

impl WaterIndirectPass {
  /// Name of the copy pass, the same as that of the resolve's copy it stands in for.
  pub(crate) const SCENE_COPY_PASS: &'static str = "scene before water";

  /// # Errors
  ///
  /// Returns an error when the shader does not compose or compile.
  pub(crate) fn new(source: PipelineSource<'_>) -> XrfResult<Self> {
    let device: &wgpu::Device = source.device;
    let layout: wgpu::BindGroupLayout = WaterSceneCopyParameters::create_layout(device);

    Ok(Self {
      copy_pipeline: PipelineSet::new(source.cache, Self::create_copy_pipeline(source, &layout)?),
      layout,
      reset: BufferInit::create(
        device,
        &wgpu::util::BufferInitDescriptor {
          label: Some("water indirect reset"),
          contents: WaterIndirectArgs::RESET.as_bytes(),
          usage: wgpu::BufferUsages::COPY_SRC,
        },
      ),
    })
  }

  /// Rebuilds the pipeline after a shader library reload (`PipelineSet::refresh`).
  ///
  /// # Errors
  ///
  /// Returns an error when the shader does not compose or compile, keeping the last pipeline.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) -> XrfResult {
    self
      .copy_pipeline
      .refresh(source.cache, || Self::create_copy_pipeline(source, &self.layout))
  }

  /// Adds the frame's indirect arguments, reset to no instance, for the water's depth pass to set.
  pub(crate) fn add_args<'a>(&'a self, graph: &mut FrameGraph<'a>) -> WaterIndirectArgs {
    let args: WaterIndirectArgs = WaterIndirectArgs {
      buffer: graph.create_buffer(GraphBufferDescriptor::new("water indirect", WaterIndirectArgs::BYTES)),
    };

    graph
      .add_encoder_pass("water indirect reset")
      .buffer(args.buffer, GraphBufferAccess::CopyDestination)
      .record(move |context| {
        let buffer: &wgpu::Buffer = context.get_buffer(args.buffer);

        context
          .get_encoder()
          .copy_buffer_to_buffer(&self.reset, 0, buffer, 0, WaterIndirectArgs::BYTES);
      });

    args
  }

  /// Adds a copy of the current frame (`handles.scene`), drawn by `args`, and returns it. Without visible water the
  /// copy is only cleared.
  pub(crate) fn add_scene_copy<'a>(
    &'a self,
    graph: &mut FrameGraph<'a>,
    handles: ViewTargetHandles,
    args: WaterIndirectArgs,
  ) -> GraphTexture {
    let (width, height) = handles.size;
    let copy: GraphTexture = graph.create_texture(GraphTextureDescriptor::new_2d(
      Self::SCENE_COPY_PASS,
      width,
      height,
      ViewTargets::SCENE,
    ));
    let parameters: WaterSceneCopyParameters = WaterSceneCopyParameters { scene: handles.scene };

    graph
      .add_raster_pass(Self::SCENE_COPY_PASS)
      .color(GraphColorAttachment::new(
        copy,
        wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
      ))
      .parameters(&parameters)
      .buffer(args.buffer, GraphBufferAccess::Indirect)
      .record(move |context| {
        let buffer: &wgpu::Buffer = context.get_buffer(args.buffer);

        context.bind(&parameters);

        let pass: &mut wgpu::RenderPass<'static> = context.get_pass();

        pass.set_pipeline(&self.copy_pipeline);
        pass.draw_indirect(buffer, 0);
      });

    copy
  }

  fn create_copy_pipeline(
    source: PipelineSource<'_>,
    layout: &wgpu::BindGroupLayout,
  ) -> XrfResult<wgpu::RenderPipeline> {
    create_fullscreen_pipeline(
      source,
      "frame/water_scene_copy",
      "fs_water_scene_copy",
      &[Some(layout)],
      ViewTargets::SCENE,
    )
  }
}
