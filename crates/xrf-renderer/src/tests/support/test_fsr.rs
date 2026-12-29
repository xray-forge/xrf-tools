use xrf_math::glam::{Mat4, Vec2, Vec3};
use xrf_renderer_contract::{CameraView, RenderDebugView};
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
use crate::shader::shader_library::ShaderLibrary;
use crate::tests::support::test_half::{decode_half, encode_half};

/// FSR over a small square frame of linear light, sampled each frame at its jitter as a drawn scene is.
pub(crate) struct TestFsr {
  context: GpuContext,
  pass: FsrPass,
  frame: ViewTargets,
  pub targets: FsrTargets,
  view: CameraView,
  runtime: GraphRuntime,
  shown: FrameTexture,
  jitter: TemporalJitter,
  previous_jitter: Vec2,
  /// Grey of the scene at a place in drawn texels.
  pub scene: Box<dyn Fn(Vec2) -> f32>,
  /// This frame's pre-exposure over the last's.
  pub exposure_change: f32,
}

impl TestFsr {
  /// Display texels a side, whose rows of 4 or 8 byte texels meet the alignment of a readback.
  pub(crate) const DISPLAY: u32 = 192;
  const NEAR: f32 = 0.2;
  const FAR: f32 = 1000.0;

  /// Creates a frame of `render` texels a side, upscaled to `DISPLAY`.
  pub(crate) fn new(context: GpuContext, render: u32, scene: impl Fn(Vec2) -> f32 + 'static) -> Self {
    let device: &wgpu::Device = &context.device;
    let shaders: ShaderLibrary = ShaderLibrary::default();
    let cache: PipelineCache = PipelineCache::new();
    let display: (u32, u32) = (Self::DISPLAY, Self::DISPLAY);

    Self {
      pass: FsrPass::new(PipelineSource {
        cache: &cache,
        device,
        shaders: &shaders,
      })
      .unwrap(),
      frame: ViewTargets::new(device, render, render),
      targets: FsrTargets::new(device, (render, render), display, ViewTargets::SCENE),
      view: CameraView::new(Vec3::ZERO, Mat4::IDENTITY, 60.0, 1.0, Self::NEAR, Self::FAR),
      runtime: GraphRuntime::new(device, &context.queue),
      shown: FrameTexture::new(
        device,
        "fsr debug view",
        display,
        FsrTargets::DEBUG,
        wgpu::TextureUsages::COPY_SRC,
      ),
      jitter: TemporalJitter::default(),
      previous_jitter: Vec2::ZERO,
      scene: Box::new(scene),
      exposure_change: 1.0,
      context,
    }
  }

  /// Draws the scene, all of it opaque, with each texel's sample moved by `jitter`.
  fn write_scene(&self, jitter: Vec2) {
    let (width, height): (u32, u32) = self.targets.render;
    let mut texels: Vec<[u16; 4]> = Vec::new();

    for y in 0..height {
      for x in 0..width {
        let half: u16 = encode_half((self.scene)(Vec2::new(x as f32, y as f32) + 0.5 + jitter));

        texels.push([half, half, half, encode_half(1.0)]);
      }
    }

    for texture in [self.frame.scene.texture(), &self.targets.opaque.texture] {
      self.context.queue.write_texture(
        texture.as_image_copy(),
        bytemuck::cast_slice(&texels),
        wgpu::TexelCopyBufferLayout {
          offset: 0,
          bytes_per_row: Some(width * 8),
          rows_per_image: Some(height),
        },
        texture.size(),
      );
    }
  }

  /// Puts the whole frame at a distance in metres, moving sideways by 4K pixels a frame.
  pub(crate) fn write_surface(&self, distance: f32, velocity: f32) {
    let mut encoder: wgpu::CommandEncoder = self.context.device.create_command_encoder(&Default::default());

    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
      label: Some("fsr test surface"),
      color_attachments: &[Some(wgpu::RenderPassColorAttachment {
        view: &self.frame.motion,
        depth_slice: None,
        resolve_target: None,
        ops: wgpu::Operations {
          load: wgpu::LoadOp::Clear(wgpu::Color {
            r: f64::from(velocity / 3840.0),
            ..wgpu::Color::TRANSPARENT
          }),
          store: wgpu::StoreOp::Store,
        },
      })],
      depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
        view: &self.frame.depth,
        depth_ops: Some(wgpu::Operations {
          // Reversed depth.
          load: wgpu::LoadOp::Clear(Self::NEAR * (Self::FAR - distance) / (distance * (Self::FAR - Self::NEAR))),
          store: wgpu::StoreOp::Store,
        }),
        stencil_ops: None,
      }),
      ..Default::default()
    });
    self.context.queue.submit([encoder.finish()]);
  }

  /// Draws and resolves a frame, with one of FSR's debug views drawn when given.
  pub(crate) fn draw(&mut self, shown: Option<RenderDebugView>) {
    let ratio: f32 = self.targets.display.0 as f32 / self.targets.render.0 as f32;
    let jitter: Vec2 = self.jitter.next(ratio);
    let uniform: FsrUniform = FsrUniform::new(
      FsrDispatch {
        render: self.targets.render,
        display: self.targets.display,
        jitter,
        previous_jitter: self.previous_jitter,
        phases: TemporalJitter::get_phases(ratio),
        frame_index: self.targets.frames.get_frame(),
        is_hdr: true,
      },
      &self.view,
    )
    .with_delta_pre_exposure(self.exposure_change);

    self.write_scene(jitter);
    self.previous_jitter = jitter;

    let mut graph: FrameGraph<'_> = FrameGraph::new();
    let mut bindings: GraphBindings<'_> = GraphBindings::new();
    let handles: ViewTargetHandles = ViewTargetHandles::import(
      &mut graph,
      &mut bindings,
      &self.frame,
      ViewTargetUses::default(),
      &self.frame.light,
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
      .execute(
        (&self.context.device, &self.context.queue),
        &mut self.runtime,
        &bindings,
      )
      .unwrap()
      .commands;

    self.context.queue.submit(commands);
    self.targets.frames.swap();
  }

  /// Returns the greys of the last resolved image, row by row.
  pub(crate) fn read_image(&self) -> Vec<f32> {
    self
      .read_texture(&self.targets.frames.get_read().history.texture)
      .as_chunks::<8>()
      .0
      .iter()
      .map(|texel| decode_half(u16::from_le_bytes([texel[0], texel[1]])))
      .collect()
  }

  /// Returns the texels of the last drawn debug view, row by row.
  pub(crate) fn read_debug_view(&self) -> Vec<[u8; 4]> {
    bytemuck::cast_slice(&self.read_texture(&self.shown.texture)).to_vec()
  }

  /// Returns the bytes of a texture of the display's size.
  fn read_texture(&self, texture: &wgpu::Texture) -> Vec<u8> {
    let device: &wgpu::Device = &self.context.device;
    let row: u32 = Self::DISPLAY * texture.format().block_copy_size(None).unwrap();
    let readback: wgpu::Buffer = device.create_buffer(&wgpu::BufferDescriptor {
      label: Some("fsr test readback"),
      size: u64::from(row * Self::DISPLAY),
      usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
      mapped_at_creation: false,
    });
    let mut encoder: wgpu::CommandEncoder = device.create_command_encoder(&Default::default());

    encoder.copy_texture_to_buffer(
      texture.as_image_copy(),
      wgpu::TexelCopyBufferInfo {
        buffer: &readback,
        layout: wgpu::TexelCopyBufferLayout {
          offset: 0,
          bytes_per_row: Some(row),
          rows_per_image: Some(Self::DISPLAY),
        },
      },
      texture.size(),
    );
    self.context.queue.submit([encoder.finish()]);
    readback.slice(..).map_async(wgpu::MapMode::Read, |_| ());
    device.poll(wgpu::PollType::wait_indefinitely()).unwrap();

    readback.slice(..).get_mapped_range().unwrap().to_vec()
  }
}
