use std::time::{Duration, Instant};

use xrf_collections::BTreeMap;
use xrf_job::testing::create_test_pool;
use xrf_math::glam::{Vec3, Vec4, camera};
use xrf_renderer_contract::{CameraFrame, RenderRect, RenderViewOptions, RenderViewportId};
use xrf_renderer_core::{GraphCompileOptions, GraphRuntime};

use crate::context::gpu_context::GpuContext;
use crate::pass::view::camera_uniform::CameraUniform;
use crate::pass::view::view_binding::ViewBinding;
use crate::shader::shader_library::ShaderLibrary;
use crate::tests::support::test_context::create_test_context;
use crate::tests::support::test_gpu::build_test_gpu;
use crate::tests::support::test_readback::read_texture;
use crate::tests::support::test_window::NullEventSink;
use crate::thread::gpu::gpu_state::GpuState;
use crate::thread::gpu::window_surfaces::WindowSurfaces;
use crate::thread::record::frame_recorder::FrameRecorder;
use crate::viewport::render_viewport::RenderViewport;
use crate::window::display_target::DisplayTarget;
use crate::window::window_frame::WindowFrame;
use crate::window::window_viewport::WindowViewport;

const VIEWPORT: RenderViewportId = RenderViewportId(1);
const WINDOW: u64 = 1;
const RECT: RenderRect = RenderRect {
  x: 0,
  y: 0,
  width: 64,
  height: 64,
};
const CLEAR: [u8; 4] = [255, 0, 0, 255];

fn create_empty_viewport(gpu: &GpuState, options: RenderViewOptions) -> RenderViewport {
  let GpuContext { device, queue, .. } = &gpu.context;
  let position: Vec3 = Vec3::new(0.0, 3.0, 5.0);
  let camera: CameraFrame = CameraFrame {
    position,
    view: camera::rh::view::look_at_mat4(position, Vec3::ZERO, Vec3::Y),
    ..CameraFrame::default()
  };
  let uniform: CameraUniform = CameraUniform::new(&camera.to_view(1.0, f32::INFINITY), RECT, Vec4::ONE);
  let binding: ViewBinding = ViewBinding::new(device, &gpu.view_layout);
  let mut viewport: RenderViewport = RenderViewport::new(VIEWPORT, WINDOW, Box::new(NullEventSink), Instant::now());

  queue.write_buffer(&binding.buffer, 0, bytemuck::bytes_of(&uniform));
  viewport.set_options(options);
  *viewport.split().binding = Some(binding);

  viewport
}

fn draw_window(gpu: &GpuState, viewport: RenderViewport) -> Vec<[u8; 4]> {
  let GpuContext { device, queue, .. } = &gpu.context;
  let texture: wgpu::Texture = device.create_texture(&wgpu::TextureDescriptor {
    label: None,
    size: wgpu::Extent3d {
      width: RECT.width,
      height: RECT.height,
      depth_or_array_layers: 1,
    },
    mip_level_count: 1,
    sample_count: 1,
    dimension: wgpu::TextureDimension::D2,
    format: DisplayTarget::CAPTURE.format,
    usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
    view_formats: &[],
    texture_binding_view_dimension: None,
  });
  let window: WindowFrame = WindowFrame {
    key: WINDOW,
    target: DisplayTarget::CAPTURE,
    width: RECT.width,
    height: RECT.height,
    is_copyable: true,
    drawn: vec![WindowViewport {
      id: VIEWPORT,
      rect: RECT,
      shown: RECT,
    }],
    clear: wgpu::Color::RED,
    is_backdrop_painted: false,
    image: None,
    acquire: Duration::ZERO,
    acquire_ahead: Duration::ZERO,
  };
  let targets: [Option<wgpu::TextureView>; 1] = [Some(texture.create_view(&Default::default()))];
  let surfaces: WindowSurfaces = WindowSurfaces::new(gpu.get_pipeline_source(&ShaderLibrary::default()));
  let viewports: BTreeMap<RenderViewportId, RenderViewport> = BTreeMap::from([(VIEWPORT, viewport)]);
  let mut runtime: GraphRuntime = GraphRuntime::new(device, queue);
  let mut recorder: FrameRecorder<'_, '_> = FrameRecorder::new(&viewports, gpu, &mut runtime);

  recorder.declare_windows(&[window], &targets, &surfaces, &[]);

  let commands: Vec<wgpu::CommandBuffer> = recorder
    .execute(&GraphCompileOptions::default(), &create_test_pool(1), |_| ())
    .unwrap()
    .commands;

  queue.submit(commands);

  read_texture(device, queue, &texture)
}

#[test]
fn draws_the_grid_of_an_empty_viewport_only_when_asked() {
  let Some(context) = create_test_context("to draw an empty viewport on") else {
    return;
  };
  let mut gpu: GpuState = build_test_gpu(context).unwrap();

  gpu
    .ensure_grid(&ShaderLibrary::default(), DisplayTarget::CAPTURE.format)
    .unwrap();

  let mut options: RenderViewOptions = RenderViewOptions::default();
  let texels: Vec<[u8; 4]> = draw_window(&gpu, create_empty_viewport(&gpu, options.clone()));

  assert!(
    texels.iter().all(|texel| *texel == CLEAR),
    "an empty viewport shows the window's clear colour by default"
  );

  options.show.is_grid_visible = true;

  let texels: Vec<[u8; 4]> = draw_window(&gpu, create_empty_viewport(&gpu, options));

  assert!(
    texels.iter().all(|texel| *texel != CLEAR),
    "the grid covers the viewport once asked for"
  );
}
