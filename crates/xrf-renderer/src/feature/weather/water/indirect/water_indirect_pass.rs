use xrf_error::XrfResult;
use xrf_renderer_core::{
  FrameGraph, GraphBufferAccess, GraphBufferDescriptor, GraphColorAttachment, GraphTexture, GraphTextureDescriptor,
  PassParameters, PipelineSet,
};

use crate::feature::weather::water::indirect::water_indirect_args::WaterIndirectArgs;
use crate::feature::weather::water::indirect::water_scene_copy_parameters::WaterSceneCopyParameters;
use crate::frame::targets::view_target_handles::ViewTargetHandles;
use crate::frame::targets::view_targets::ViewTargets;
use crate::pass::build::fullscreen_pipeline::create_fullscreen_pipeline;
use crate::pass::build::pipeline_source::PipelineSource;

/// Declares the frame's indirect arguments the passes about the refractive water's surface draw by
/// (`WaterIndirectArgs`), which the water's depth pass sets where any of the water shows, and copies the frame before
/// the water by them where the water alone reads that copy: water in the frustum that every nearer surface hides costs
/// no copy or blur, with no frame's delay. Its owner, the water pass, refreshes it.
pub(crate) struct WaterIndirectPass {
  /// The copy's parameters' layout, made once, so a pipeline made again keys the cache as the last did.
  layout: wgpu::BindGroupLayout,
  copy_pipeline: PipelineSet<wgpu::RenderPipeline>,
  /// The arguments each frame's are reset to (`WaterIndirectArgs::RESET`), copied from.
  reset: wgpu::Buffer,
}

impl WaterIndirectPass {
  /// The pass copying the frame before the water, named as the resolve's copy it stands in for.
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
      reset: wgpu::util::DeviceExt::create_buffer_init(
        device,
        &wgpu::util::BufferInitDescriptor {
          label: Some("water indirect reset"),
          contents: WaterIndirectArgs::RESET.as_bytes(),
          usage: wgpu::BufferUsages::COPY_SRC,
        },
      ),
    })
  }

  /// Makes its pipeline again where the shader library was reloaded since (`PipelineSet::refresh`).
  ///
  /// # Errors
  ///
  /// Returns an error when the shader does not compose or compile, keeping the last pipeline.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) -> XrfResult {
    self
      .copy_pipeline
      .refresh(source.cache, || Self::create_copy_pipeline(source, &self.layout))
  }

  /// Declares the frame's indirect arguments, reset to no instance, for the water's depth pass to set.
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

  /// Declares the copy of the frame as it stands now (`handles.scene`), drawn by `args`: texel for texel where any of
  /// the water shows, nothing but the clear where none does. Answers the copy.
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
