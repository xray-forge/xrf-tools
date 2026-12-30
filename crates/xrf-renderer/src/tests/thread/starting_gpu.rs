use std::sync::MutexGuard;

use wgpu::util::StagingBelt;
use xrf_renderer_contract::{
  RenderRect, RenderUiOverlay, RenderUiOverlayMesh, RenderUiOverlayTexture, RenderUiOverlayTextureId,
  RenderUiOverlayTextures, RenderUiOverlayVertex,
};
use xrf_renderer_core::FrameEncoder;

use crate::pass::build::pipeline_source::PipelineSource;
use crate::shader::shader_library::ShaderLibrary;
use crate::tests::support::test_context::{create_test_context, get_test_pipelines};
use crate::tests::support::test_gpu::lock_pass_build;
use crate::tests::support::test_readback::read_texture;
use crate::tests::support::test_workers::create_workers;
use crate::thread::gpu::gpu_build_inputs::GpuBuildInputs;
use crate::thread::gpu::persistent_pipeline_cache::PersistentPipelineCache;
use crate::thread::gpu::running_gpu::RunningGpu;
use crate::thread::gpu::starting_gpu::StartingGpu;
use crate::viewport::ui_overlay::viewport_ui_overlay::ViewportUiOverlay;

const SIZE: u32 = 64;
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const WHITE: RenderUiOverlayTextureId = RenderUiOverlayTextureId(1);

fn create_ui_overlay() -> ViewportUiOverlay {
  let mut ui_overlay: ViewportUiOverlay = ViewportUiOverlay::default();
  let half: f32 = (SIZE / 2) as f32;
  let corner = |x: f32, y: f32| RenderUiOverlayVertex {
    position: [x, y],
    uv: [0.0, 0.0],
    color: [255; 4],
  };

  ui_overlay.change_textures(RenderUiOverlayTextures {
    set: vec![RenderUiOverlayTexture {
      id: WHITE,
      origin: None,
      width: 1,
      height: 1,
      pixels: vec![255; 4],
      is_nearest: true,
    }],
    free: vec![],
  });
  ui_overlay.set(RenderUiOverlay {
    meshes: vec![RenderUiOverlayMesh {
      clip: RenderRect {
        x: 0,
        y: 0,
        width: SIZE,
        height: SIZE,
      },
      texture: WHITE,
      vertices: vec![
        corner(0.0, 0.0),
        corner(half, 0.0),
        corner(half, SIZE as f32),
        corner(0.0, SIZE as f32),
      ],
      indices: vec![0, 1, 2, 0, 2, 3],
    }],
  });

  ui_overlay
}

fn draw_ui_overlay(running: &RunningGpu, ui_overlay: &ViewportUiOverlay) -> [[u8; 4]; 2] {
  let device: &wgpu::Device = &running.gpu.context.device;
  let texture: wgpu::Texture = device.create_texture(&wgpu::TextureDescriptor {
    label: None,
    size: wgpu::Extent3d {
      width: SIZE,
      height: SIZE,
      depth_or_array_layers: 1,
    },
    mip_level_count: 1,
    sample_count: 1,
    dimension: wgpu::TextureDimension::D2,
    format: FORMAT,
    usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
    view_formats: &[],
    texture_binding_view_dimension: None,
  });
  let view: wgpu::TextureView = texture.create_view(&Default::default());
  let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));

  {
    let mut pass: wgpu::RenderPass<'_> = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
      label: None,
      color_attachments: &[Some(wgpu::RenderPassColorAttachment {
        view: &view,
        depth_slice: None,
        resolve_target: None,
        ops: wgpu::Operations {
          load: wgpu::LoadOp::Clear(wgpu::Color::RED),
          store: wgpu::StoreOp::Store,
        },
      })],
      ..Default::default()
    });

    running
      .surfaces
      .ui_overlay
      .draw(&mut pass, FORMAT, SIZE, SIZE, ui_overlay);
  }

  let (commands, _): (wgpu::CommandBuffer, StagingBelt) = encoder.finish();

  running.gpu.context.queue.submit([commands]);

  let texels: Vec<[u8; 4]> = read_texture(device, &running.gpu.context.queue, &texture);
  let at = |x: u32| -> [u8; 4] { texels[(SIZE / 2 * SIZE + x) as usize] };

  [at(SIZE / 4), at(SIZE * 3 / 4)]
}

#[test]
fn hands_a_ui_overlay_brought_up_while_starting_on_to_the_running_gpu() {
  let Some(context) = create_test_context("to draw a ui_overlay with") else {
    return;
  };
  let shaders: ShaderLibrary = ShaderLibrary::default();
  let _building: MutexGuard<'_, ()> = lock_pass_build();
  let persistent_pipelines: PersistentPipelineCache = PersistentPipelineCache::in_memory(get_test_pipelines(&context));
  let mut starting: StartingGpu = StartingGpu::begin(
    context,
    persistent_pipelines,
    GpuBuildInputs {
      shaders: &shaders,
      workers: &create_workers(),
      derived_data: None,
    },
  )
  .unwrap();
  let mut ui_overlay: ViewportUiOverlay = create_ui_overlay();
  let mut encoder: FrameEncoder = starting.begin_encoder();

  starting
    .surfaces
    .ui_overlay
    .prepare(
      &starting.context.device,
      &starting.context.queue,
      &mut encoder,
      PipelineSource {
        cache: &starting.pipelines,
        device: &starting.context.device,
        shaders: &shaders,
      },
      FORMAT,
      &mut ui_overlay,
    )
    .unwrap();

  let (commands, belt): (wgpu::CommandBuffer, StagingBelt) = encoder.finish();

  starting.context.queue.submit([commands]);
  starting.belt = Some(belt);

  assert!(ui_overlay.is_drawn(), "the starting GPU uploaded the ui_overlay");
  assert!(ui_overlay.changed.is_empty() && !ui_overlay.is_ui_overlay_changed);

  let running: RunningGpu = match starting.finish() {
    Ok(running) => running,
    Err(error) => panic!("The passes cannot be built: {error}"),
  };

  assert!(running.belt.is_some(), "the frames' belt goes on into the running GPU");
  assert_eq!(draw_ui_overlay(&running, &ui_overlay), [[255; 4], [255, 0, 0, 255]]);
}
