use std::sync::Arc;

use xrf_math::glam::{Mat4, Vec2, Vec4};
use xrf_renderer_contract::RenderRect;
use xrf_renderer_core::{
  FrameEncoder, FrameGraph, GraphBindings, GraphColorAttachment, GraphCompileOptions, GraphRuntime, GraphTexture,
  PipelineCache,
};

use crate::context::gpu_context::GpuContext;
use crate::feature::image::resolve::temporal::temporal_frame::TemporalFrame;
use crate::feature::image::resolve::temporal::temporal_parameters::TemporalParameters;
use crate::feature::image::resolve::temporal::temporal_pass::TemporalPass;
use crate::feature::image::resolve::temporal::temporal_uniform::TemporalUniform;
use crate::frame::targets::frame_texture::FrameTexture;
use crate::frame::targets::history::History;
use crate::frame::targets::view_targets::ViewTargets;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::pass::view::camera_uniform::CameraUniform;
use crate::pass::view::view_binding::ViewBinding;
use crate::shader::shader_library::ShaderLibrary;
use crate::tests::support::test_context::get_test_pipelines;
use crate::tests::support::test_upscaled_frame::TestUpscaledFrame;

/// TAA over a small frame seen by a standing camera.
pub(crate) struct TestTemporal {
  pub frame: TestUpscaledFrame,
  /// Whether a translucent surface covers the whole scene.
  pub is_covered: bool,
  /// Black, the opaque scene behind a covering surface.
  behind: FrameTexture,
  pass: TemporalPass,
  camera: ViewBinding,
  history: History<FrameTexture>,
  flicker: History<FrameTexture>,
  runtime: GraphRuntime,
}

impl TestTemporal {
  /// Creates a frame of `size` texels a side, upscaled to the test display.
  pub(crate) fn new(context: GpuContext, size: u32, scene: impl Fn(Vec2) -> f32 + 'static) -> Self {
    let device: &wgpu::Device = &context.device;
    let shaders: ShaderLibrary = ShaderLibrary::default();
    let cache: Arc<PipelineCache> = get_test_pipelines(&context);
    let view_layout: wgpu::BindGroupLayout = ViewBinding::create_layout(device);
    let create = |format: wgpu::TextureFormat| {
      History::new(|_| {
        FrameTexture::new(
          device,
          "temporal test history",
          (TestUpscaledFrame::DISPLAY, TestUpscaledFrame::DISPLAY),
          format,
          wgpu::TextureUsages::COPY_SRC,
        )
      })
    };

    Self {
      pass: TemporalPass::new(
        PipelineSource {
          cache: &cache,
          device,
          shaders: &shaders,
        },
        &view_layout,
      )
      .unwrap(),
      camera: ViewBinding::new(device, &view_layout),
      history: create(TemporalPass::HISTORY),
      flicker: create(TemporalPass::FLICKER),
      behind: FrameTexture::new(
        device,
        "temporal test backdrop",
        (size, size),
        ViewTargets::SCENE,
        wgpu::TextureUsages::empty(),
      ),
      is_covered: false,
      runtime: GraphRuntime::new(device, &context.queue),
      frame: TestUpscaledFrame::new(context, size, scene),
    }
  }

  /// Draws and resolves a frame.
  pub(crate) fn draw(&mut self) {
    let jitter: Vec2 = self.frame.draw_scene();
    let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&self.frame.context.device, &self.frame.context.queue);
    let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));
    let rect: RenderRect = RenderRect {
      x: 0,
      y: 0,
      width: self.frame.size,
      height: self.frame.size,
    };

    self.camera.write(
      &mut encoder,
      &CameraUniform::new(&self.frame.view, rect, Vec4::ONE).with_linear_scene(true),
    );
    queue.submit([encoder.finish().0]);

    let projection: Mat4 = self.frame.view.get_view_projection();
    let uniform: TemporalUniform = TemporalUniform::new(TemporalFrame {
      current: projection,
      previous: projection,
      previous_view: self.frame.view.view,
      jitter,
      is_history_valid: self.history.is_valid(),
      history_scale: 1.0,
    });
    let mut graph: FrameGraph<'_> = FrameGraph::new();
    let mut bindings: GraphBindings<'_> = GraphBindings::new();
    let scene: GraphTexture = bindings.import_view(&mut graph, "scene", &self.frame.targets.scene);
    let [resolved, history] = self
      .history
      .get_sides()
      .map(|side| bindings.import_view(&mut graph, "history", &side.view));
    let [flickered, flicker_history] = self
      .flicker
      .get_sides()
      .map(|side| bindings.import_view(&mut graph, "flicker", &side.view));
    let parameters: TemporalParameters<'_> = TemporalParameters {
      frame: scene,
      depth_target: bindings.import_view(&mut graph, "depth", &self.frame.targets.depth),
      history,
      history_sampler: self.pass.get_sampler(),
      temporal: self.runtime.push_uniform(&uniform),
      motion_target: bindings.import_view(&mut graph, "motion", &self.frame.targets.motion),
      opaque: if self.is_covered {
        bindings.import_view(&mut graph, "behind", &self.behind.view)
      } else {
        scene
      },
      flicker_history,
    };
    let (pass, camera): (&TemporalPass, &ViewBinding) = (&self.pass, &self.camera);

    graph
      .add_raster_pass("temporal")
      .parameters(&parameters)
      .color(GraphColorAttachment::new(
        resolved,
        wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
      ))
      .color(GraphColorAttachment::new(
        flickered,
        wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
      ))
      .record(move |context| pass.record(context, camera, &parameters));

    let commands: Vec<wgpu::CommandBuffer> = graph
      .compile(&GraphCompileOptions::default())
      .unwrap()
      .execute((device, queue), &mut self.runtime, &bindings)
      .unwrap()
      .commands;

    queue.submit(commands);
    self.history.swap();
    self.flicker.swap();
  }

  /// Returns the greys of the last resolved image, row by row.
  pub(crate) fn read_image(&self) -> Vec<f32> {
    self.frame.read_greys(&self.history.get_read().texture)
  }
}
