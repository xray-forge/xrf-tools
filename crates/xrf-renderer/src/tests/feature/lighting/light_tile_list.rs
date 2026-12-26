use xrf_collections::BTreeSet;
use xrf_math::glam::{Mat4, Vec3, Vec4};
use xrf_renderer_contract::{CameraView, RenderLightShadowFilter, RenderRect};
use xrf_renderer_core::{
  BufferInit, FrameGraph, GraphBindings, GraphBuffer, GraphBufferAccess, GraphCompileOptions, GraphDeclaration,
  GraphDepthAttachment, GraphRuntime, GraphTexture, GraphTextureDescriptor, StorageArray, StorageArrayMut,
};

use crate::feature::lighting::lights::lights_pass::LightsPass;
use crate::feature::lighting::lights::lights_uniform::LightsUniform;
use crate::feature::lighting::lights::tiles::light_tile_list::LightTileList;
use crate::feature::lighting::lights::tiles::light_tile_list_parameters::LightTileListParameters;
use crate::frame::frame_encoder::FrameEncoder;
use crate::frame::targets::view_targets::ViewTargets;
use crate::pass::build::screen_tiles::ScreenTiles;
use crate::pass::level_passes::LevelPasses;
use crate::pass::view::camera_uniform::CameraUniform;
use crate::pass::view::view_binding::ViewBinding;
use crate::shader::shader_library::ShaderLibrary;
use crate::tests::support::test_context::create_test_context;
use crate::tests::support::test_gpu::build_test_gpu;
use crate::thread::gpu::gpu_state::GpuState;

// Clusters 100 pixels a side, which tiles of 16 do not divide.
const SIZE: (u32, u32) = (1600, 900);
const DISTANCE: f32 = 10.0;

struct ListedTiles {
  args: Vec<u32>,
  tiles: BTreeSet<(u32, u32)>,
}

fn create_view() -> CameraView {
  CameraView::new(
    Vec3::ZERO,
    Mat4::IDENTITY,
    60.0,
    SIZE.0 as f32 / SIZE.1 as f32,
    0.2,
    500.0,
  )
}

fn get_cluster(view: &CameraView, column: u32, row: u32) -> usize {
  let (near, far): (f32, f32) = view.get_depth_range();
  let slice: u32 = ((DISTANCE / near).ln() / (far / near).ln() * 24.0) as u32;

  (column + row * 16 + slice * 16 * 9) as usize
}

fn list_tiles(gpu: &mut GpuState, shaders: &ShaderLibrary, counts: &[u32], depth: f32) -> ListedTiles {
  let view: CameraView = create_view();
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&gpu.context.device, &gpu.context.queue);
  let binding: ViewBinding = ViewBinding::new(device, &gpu.view_layout);
  let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));

  binding.write(
    &mut encoder,
    &CameraUniform::new(
      &view,
      RenderRect {
        x: 0,
        y: 0,
        width: SIZE.0,
        height: SIZE.1,
      },
      Vec4::ONE,
    ),
  );
  queue.submit([encoder.finish().0]);

  let tiles_bytes: u64 = u64::from(ScreenTiles::count(SIZE, LightTileList::TILE)) * size_of::<u32>() as u64;
  let args_bytes: u64 = size_of_val(&LightTileList::RESET) as u64;
  let counts: wgpu::Buffer = BufferInit::create(
    device,
    &wgpu::util::BufferInitDescriptor {
      label: Some("light tile test counts"),
      contents: bytemuck::cast_slice(counts),
      usage: wgpu::BufferUsages::STORAGE,
    },
  );
  let readback: wgpu::Buffer = device.create_buffer(&wgpu::BufferDescriptor {
    label: Some("light tile test readback"),
    size: args_bytes + tiles_bytes,
    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
    mapped_at_creation: false,
  });
  let passes: LevelPasses<'_> = gpu.get_level_passes(shaders);
  let mut runtime: GraphRuntime = GraphRuntime::new(device, queue);
  let mut graph: FrameGraph<'_> = FrameGraph::new();
  let mut bindings: GraphBindings<'_> = GraphBindings::new();
  let depth_target: GraphTexture = graph.create_texture(GraphTextureDescriptor::new_2d(
    "light tile test depth",
    SIZE.0,
    SIZE.1,
    ViewTargets::DEPTH,
  ));
  let counts: GraphBuffer = bindings.import_buffer(&mut graph, "light tile test counts", &counts);
  let list: LightTileList = LightTileList::new(&mut graph, SIZE);

  list.add_reset(
    GraphDeclaration::new(&mut graph, &mut bindings, &mut runtime),
    passes.lighting.lights.get_tile_reset(),
  );

  let parameters: LightTileListParameters = LightTileListParameters {
    depth_target,
    counts: StorageArray::new(counts),
    lights: runtime.push_uniform(&LightsUniform::new(1, &view, RenderLightShadowFilter::Engine)),
    light_tiles_out: StorageArrayMut::new(list.tiles),
    light_tile_args_out: StorageArrayMut::new(list.args),
  };

  graph
    .add_raster_pass("light tile test depth")
    .depth(GraphDepthAttachment::new(depth_target, wgpu::LoadOp::Clear(depth)))
    .record(|_| ());
  graph
    .add_compute_pass("light tile list")
    .parameters(&parameters)
    .record(|context| {
      passes
        .lighting
        .lights
        .record_tile_list(context, &binding, &parameters, SIZE);
    });
  graph
    .add_encoder_pass("light tile test readback")
    .buffer(list.args, GraphBufferAccess::CopySource)
    .buffer(list.tiles, GraphBufferAccess::CopySource)
    .keep()
    .record(|context| {
      let (args, tiles) = (context.get_buffer(list.args), context.get_buffer(list.tiles));
      let encoder: &mut wgpu::CommandEncoder = context.get_encoder();

      encoder.copy_buffer_to_buffer(args, 0, &readback, 0, args_bytes);
      encoder.copy_buffer_to_buffer(tiles, 0, &readback, args_bytes, tiles_bytes);
    });

  let commands: Vec<wgpu::CommandBuffer> = graph
    .compile(&GraphCompileOptions::default())
    .unwrap()
    .execute((device, queue), &mut runtime, &bindings)
    .unwrap()
    .commands;

  queue.submit(commands);
  readback.slice(..).map_async(wgpu::MapMode::Read, |_| ());
  device.poll(wgpu::PollType::wait_indefinitely()).unwrap();

  let words: Vec<u32> = bytemuck::cast_slice(&readback.slice(..).get_mapped_range().unwrap()).to_vec();
  let (args, tiles): (&[u32], &[u32]) = words.split_at(LightTileList::RESET.len());
  let listed: usize = args[1] as usize;
  let unique: BTreeSet<(u32, u32)> = tiles[..listed]
    .iter()
    .map(|entry| (entry & 0xffff, entry >> 16))
    .collect();

  assert_eq!(unique.len(), listed, "a tile is listed once");

  ListedTiles {
    args: args.to_vec(),
    tiles: unique,
  }
}

#[test]
fn lists_the_tiles_whose_pixels_a_light_may_reach() {
  let Some(context) = create_test_context("to list light tiles") else {
    return;
  };
  let shaders: ShaderLibrary = ShaderLibrary::default();
  let mut gpu: GpuState = build_test_gpu(context, &shaders).unwrap();
  let scope: wgpu::ErrorScopeGuard = gpu.context.device.push_error_scope(wgpu::ErrorFilter::Validation);
  let view: CameraView = create_view();
  let depth: f32 = view.projection.project_point3(Vec3::NEG_Z * DISTANCE).z;
  let clusters: usize = LightsPass::LIGHT_CLUSTERS as usize;
  let mut counts: Vec<u32> = vec![0; clusters];

  counts[get_cluster(&view, 3, 2)] = 1;

  let listed: ListedTiles = list_tiles(&mut gpu, &shaders, &counts, depth);
  // Pixels 300 to 400 across and 200 to 300 down. The next column starts at 400 and lists them for its first texel's
  // contact shadows; the next row starts at 304, past them.
  let expected: BTreeSet<(u32, u32)> = (18..=25).flat_map(|x| (12..=18).map(move |y| (x, y))).collect();

  assert_eq!(listed.tiles, expected);
  assert_eq!(
    listed.args,
    [6, 56, 0, 0, LightTileList::ROW, 1, 1, LightTileList::ROW, 1, 4]
  );

  let empty: ListedTiles = list_tiles(&mut gpu, &shaders, &vec![0; clusters], depth);

  assert_eq!(empty.args, LightTileList::RESET);

  let sky: ListedTiles = list_tiles(&mut gpu, &shaders, &vec![1; clusters], 0.0);

  assert_eq!(sky.args, LightTileList::RESET);

  let whole: ListedTiles = list_tiles(&mut gpu, &shaders, &vec![1; clusters], depth);
  let count: u32 = ScreenTiles::count(SIZE, LightTileList::TILE);

  assert_eq!(
    whole.args,
    [
      6,
      count,
      0,
      0,
      LightTileList::ROW,
      count.div_ceil(LightTileList::ROW),
      1,
      LightTileList::ROW,
      count.div_ceil(LightTileList::ROW),
      4
    ]
  );
  assert!(pollster::block_on(scope.pop()).is_none());
}
