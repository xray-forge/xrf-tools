use std::sync::Arc;

use xrf_math::glam::{Mat4, Vec2};
use xrf_renderer_contract::RenderDebugView;
use xrf_renderer_core::{
  FrameGraph, GraphBindings, GraphCompileOptions, GraphDeclaration, GraphRuntime, GraphTexture, PipelineCache,
};

use crate::context::gpu_context::GpuContext;
use crate::feature::image::resolve::fsr::fsr_dispatch::FsrDispatch;
use crate::feature::image::resolve::fsr::fsr_pass::FsrPass;
use crate::feature::image::resolve::fsr::fsr_uniform::FsrUniform;
use crate::feature::image::resolve::fsr::targets::fsr_targets::FsrTargets;
use crate::feature::image::resolve::temporal_jitter::TemporalJitter;
use crate::frame::targets::frame_texture::FrameTexture;
use crate::frame::targets::view_target_handles::ViewTargetHandles;
use crate::frame::targets::view_target_uses::ViewTargetUses;
use crate::frame::targets::view_targets::ViewTargets;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::pass::view::first_person_lens::FirstPersonLens;
use crate::shader::shader_library::ShaderLibrary;
use crate::tests::support::test_context::get_test_pipelines;
use crate::tests::support::test_readback::read_texture;
use crate::tests::support::test_upscaled_frame::TestUpscaledFrame;

/// FSR over a small frame.
pub(crate) struct TestFsr {
  pub frame: TestUpscaledFrame,
  pub targets: FsrTargets,
  /// This frame's pre-exposure over the last's.
  pub exposure_change: f32,
  /// Whether a translucent surface covers the whole scene, black behind it.
  pub is_covered: bool,
  /// View matrix of the last frame; this frame's is the identity.
  pub previous_view: Mat4,
  /// Lens of the first-person places, if any are drawn.
  pub first_person: Option<FirstPersonLens>,
  pass: FsrPass,
  runtime: GraphRuntime,
  shown: FrameTexture,
  previous_jitter: Vec2,
}

impl TestFsr {
  /// Creates a frame of `size` texels a side, upscaled to the test display.
  pub(crate) fn new(context: GpuContext, size: u32, scene: impl Fn(Vec2) -> f32 + 'static) -> Self {
    let device: &wgpu::Device = &context.device;
    let shaders: ShaderLibrary = ShaderLibrary::default();
    let cache: Arc<PipelineCache> = get_test_pipelines(&context);
    let display: (u32, u32) = (TestUpscaledFrame::DISPLAY, TestUpscaledFrame::DISPLAY);

    Self {
      pass: FsrPass::new(PipelineSource {
        cache: &cache,
        device,
        shaders: &shaders,
      })
      .unwrap(),
      targets: FsrTargets::new(device, (size, size), display, ViewTargets::SCENE),
      runtime: GraphRuntime::new(device, &context.queue),
      shown: FrameTexture::new(
        device,
        "fsr debug view",
        display,
        FsrTargets::DEBUG,
        wgpu::TextureUsages::COPY_SRC,
      ),
      previous_jitter: Vec2::ZERO,
      exposure_change: 1.0,
      is_covered: false,
      previous_view: Mat4::IDENTITY,
      first_person: None,
      frame: TestUpscaledFrame::new(context, size, scene),
    }
  }

  /// Draws and resolves a frame, with one of FSR's debug views drawn when given.
  pub(crate) fn draw(&mut self, shown: Option<RenderDebugView>) {
    let jitter: Vec2 = self.frame.draw_scene();
    let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&self.frame.context.device, &self.frame.context.queue);
    let opaque: &wgpu::Texture = &self.targets.opaque.texture;
    let mut encoder: wgpu::CommandEncoder = device.create_command_encoder(&Default::default());

    if !self.is_covered {
      encoder.copy_texture_to_texture(
        self.frame.targets.scene.texture().as_image_copy(),
        opaque.as_image_copy(),
        opaque.size(),
      );
    }

    queue.submit([encoder.finish()]);

    let uniform: FsrUniform = FsrUniform::new(
      FsrDispatch {
        render: self.targets.render,
        display: self.targets.display,
        jitter,
        previous_jitter: self.previous_jitter,
        phases: TemporalJitter::get_phases(self.frame.get_ratio()),
        frame_index: self.targets.frames.get_frame(),
        previous_view: self.previous_view,
        first_person: self.first_person,
        is_hdr: true,
      },
      &self.frame.view,
    )
    .with_delta_pre_exposure(self.exposure_change);

    self.previous_jitter = jitter;

    let mut graph: FrameGraph<'_> = FrameGraph::new();
    let mut bindings: GraphBindings<'_> = GraphBindings::new();
    let handles: ViewTargetHandles = ViewTargetHandles::import(
      &mut graph,
      &mut bindings,
      &self.frame.targets,
      ViewTargetUses::default(),
      &self.frame.targets.light,
    );
    let debug: Option<(RenderDebugView, GraphTexture)> = shown.map(|view| {
      (
        view,
        bindings.import_view(&mut graph, "fsr debug view", &self.shown.view),
      )
    });

    self.pass.add_passes(
      GraphDeclaration::new(&mut graph, &mut bindings, &mut self.runtime),
      handles,
      &self.targets,
      &uniform,
      debug,
    );

    let compiled = graph.compile(&GraphCompileOptions::default()).unwrap();

    assert!(compiled.get_culled().is_empty(), "culled {:?}", compiled.get_culled());

    let commands: Vec<wgpu::CommandBuffer> = compiled
      .execute((device, queue), &mut self.runtime, &bindings)
      .unwrap()
      .commands;

    queue.submit(commands);
    self.targets.frames.swap();
  }

  /// Returns the greys of the last resolved image, row by row.
  pub(crate) fn read_image(&self) -> Vec<f32> {
    self.frame.read_greys(&self.targets.frames.get_read().history.texture)
  }

  /// Returns the mean share of the image the last frame gave, where it drew that debug view, which shows its square
  /// root.
  pub(crate) fn read_frame_share(&self) -> f32 {
    let shown: Vec<[u8; 4]> = self.read_debug_view();

    shown
      .iter()
      .map(|texel| (f32::from(texel[0]) / 255.0).powi(2))
      .sum::<f32>()
      / shown.len() as f32
  }

  /// Returns the texels of the last drawn debug view, row by row.
  pub(crate) fn read_debug_view(&self) -> Vec<[u8; 4]> {
    let GpuContext { device, queue, .. } = &self.frame.context;

    read_texture(device, queue, &self.shown.texture)
  }
}
