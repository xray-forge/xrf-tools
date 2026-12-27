use wgpu::util::DeviceExt;
use xrf_collections::BTreeSet;
use xrf_math::glam::{Mat4, Vec2, Vec3, Vec4};
use xrf_renderer_contract::{CameraView, RenderRect};
use xrf_renderer_core::{BufferInit, FrameGraph, GraphBindings, GraphCompileOptions, GraphRuntime, StorageValue};

use crate::feature::effects::display_blend::display_blend_parameters::DisplayBlendParameters;
use crate::feature::effects::display_blend::display_blend_pass::DisplayBlendPass;
use crate::feature::image::exposure::adaptation::exposure_state::ExposureState;
use crate::frame::frame_encoder::FrameEncoder;
use crate::frame::targets::screen_tiles::ScreenTiles;
use crate::frame::targets::view_targets::ViewTargets;
use crate::pass::frame_lighting::lighting_uniform::LightingUniform;
use crate::pass::level_passes::LevelPasses;
use crate::pass::view::camera_uniform::CameraUniform;
use crate::pass::view::view_binding::ViewBinding;
use crate::shader::shader_library::ShaderLibrary;
use crate::tests::support::test_context::create_test_context;
use crate::tests::support::test_gpu::build_test_gpu;
use crate::thread::gpu::gpu_state::GpuState;

// The rows are no multiple of a workgroup's; a row takes the 512 bytes a copy aligns to.
const SIZE: (u32, u32) = (64, 37);
const SCENE: [u16; 4] = [0x3266, 0x3800, 0x3a00, 0x3400];
const ONE: u16 = 0x3c00;

type Texels = Vec<[u16; 4]>;

fn lay(gpu: &GpuState, shaders: &ShaderLibrary, drawn_in: &[((u32, u32), [u16; 4])], tiles: &ScreenTiles) -> Texels {
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&gpu.context.device, &gpu.context.queue);
  let passes: LevelPasses<'_> = gpu.get_level_passes(shaders);
  let view: ViewBinding = ViewBinding::new(device, &gpu.view_layout);
  let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));
  let camera: CameraView = CameraView::new(Vec3::ZERO, Mat4::IDENTITY, 60.0, 1.0, 0.1, 100.0);
  let rect: RenderRect = RenderRect {
    x: 0,
    y: 0,
    width: SIZE.0,
    height: SIZE.1,
  };

  view.write(
    &mut encoder,
    &CameraUniform::new(&camera, rect, Vec4::ONE).with_linear_scene(true),
  );
  queue.submit([encoder.finish().0]);

  let extent: wgpu::Extent3d = wgpu::Extent3d {
    width: SIZE.0,
    height: SIZE.1,
    depth_or_array_layers: 1,
  };
  let create = |label: &'static str, texels: &Texels| -> wgpu::Texture {
    device.create_texture_with_data(
      queue,
      &wgpu::TextureDescriptor {
        label: Some(label),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: ViewTargets::SCENE,
        usage: wgpu::TextureUsages::STORAGE_BINDING
          | wgpu::TextureUsages::TEXTURE_BINDING
          | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
      },
      Default::default(),
      bytemuck::cast_slice(texels),
    )
  };
  let mut layered: Texels = vec![[0; 4]; (SIZE.0 * SIZE.1) as usize];

  for ((x, y), texel) in drawn_in {
    layered[(y * SIZE.0 + x) as usize] = *texel;
  }

  let scene: wgpu::Texture = create("blend test scene", &vec![SCENE; layered.len()]);
  let layer: wgpu::Texture = create("blend test layer", &layered);
  let (scene_view, layer_view) = (
    scene.create_view(&Default::default()),
    layer.create_view(&Default::default()),
  );
  let exposure: wgpu::Buffer = BufferInit::create(
    device,
    &wgpu::util::BufferInitDescriptor {
      label: Some("blend test exposure"),
      contents: bytemuck::bytes_of(&ExposureState {
        adapted: 1.0,
        used: 1.0,
        ..bytemuck::Zeroable::zeroed()
      }),
      usage: wgpu::BufferUsages::STORAGE,
    },
  );
  let rects: Vec<RenderRect> = tiles.get_rects(SIZE);
  let mut runtime: GraphRuntime = GraphRuntime::new(device, queue);
  let mut graph: FrameGraph<'_> = FrameGraph::new();
  let mut bindings: GraphBindings<'_> = GraphBindings::new();
  let target = bindings.import_view(&mut graph, "blend test scene", &scene_view);
  let parameters: DisplayBlendParameters = DisplayBlendParameters {
    scene: target,
    layer: bindings.import_view(&mut graph, "blend test layer", &layer_view),
    lighting: runtime.push_uniform(&<LightingUniform as bytemuck::Zeroable>::zeroed()),
    exposure: StorageValue::new(bindings.import_buffer(&mut graph, "blend test exposure", &exposure)),
  };

  graph
    .add_compute_pass("blend test")
    .parameters(&parameters)
    .record(|context| passes.effects.display_blend.record(context, &view, &parameters, &rects));

  let commands: Vec<wgpu::CommandBuffer> = graph
    .compile(&GraphCompileOptions::default())
    .unwrap()
    .execute((device, queue), &mut runtime, &bindings)
    .unwrap()
    .commands;

  queue.submit(commands);

  let row: u32 = SIZE.0 * size_of::<[u16; 4]>() as u32;
  let readback: wgpu::Buffer = device.create_buffer(&wgpu::BufferDescriptor {
    label: Some("blend test readback"),
    size: u64::from(row * SIZE.1),
    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
    mapped_at_creation: false,
  });
  let mut encoder: wgpu::CommandEncoder = device.create_command_encoder(&Default::default());

  encoder.copy_texture_to_buffer(
    scene.as_image_copy(),
    wgpu::TexelCopyBufferInfo {
      buffer: &readback,
      layout: wgpu::TexelCopyBufferLayout {
        offset: 0,
        bytes_per_row: Some(row),
        rows_per_image: None,
      },
    },
    extent,
  );
  queue.submit([encoder.finish()]);
  readback.slice(..).map_async(wgpu::MapMode::Read, |_| ());
  device.poll(wgpu::PollType::wait_indefinitely()).unwrap();

  bytemuck::cast_slice(&readback.slice(..).get_mapped_range().unwrap()).to_vec()
}

fn list_changed(texels: &Texels) -> BTreeSet<(u32, u32)> {
  texels
    .iter()
    .enumerate()
    .filter(|(_, texel)| **texel != SCENE)
    .map(|(index, _)| (index as u32 % SIZE.0, index as u32 / SIZE.0))
    .collect()
}

// Added light has no cover, and the last column and row lie in workgroups the frame cuts short.
#[test]
fn lays_a_layer_only_where_it_was_drawn_and_keeps_every_other_texel() {
  let Some(context) = create_test_context("to blend with") else {
    return;
  };
  let shaders: ShaderLibrary = ShaderLibrary::default();
  let gpu: GpuState = build_test_gpu(context, &shaders).unwrap();
  let covered: [u16; 4] = [0, 0, 0, ONE];
  let added: [u16; 4] = [0x3000, 0x3000, 0x3000, 0];
  let drawn_in: [((u32, u32), [u16; 4]); 4] = [
    ((0, 0), covered),
    ((21, 9), added),
    ((22, 9), covered),
    ((SIZE.0 - 1, SIZE.1 - 1), added),
  ];
  let whole: Texels = lay(&gpu, &shaders, &drawn_in, &ScreenTiles::new_whole());

  assert_eq!(list_changed(&whole), drawn_in.iter().map(|(at, _)| *at).collect());
  assert_eq!(whole[0], [0, 0, 0, SCENE[3]], "the scene keeps its alpha");
  assert!(whole.iter().all(|texel| texel[3] == SCENE[3]));
  assert!(whole.last().unwrap()[0] > SCENE[0], "added light brightens");

  assert!(list_changed(&lay(&gpu, &shaders, &[], &ScreenTiles::new_whole())).is_empty());
}

// Two rectangles that meet inside a workgroup of the upper one.
#[test]
fn blends_a_texel_once_where_rectangles_of_tiles_meet() {
  let Some(context) = create_test_context("to blend with") else {
    return;
  };
  let shaders: ShaderLibrary = ShaderLibrary::default();
  let gpu: GpuState = build_test_gpu(context, &shaders).unwrap();
  let added: [u16; 4] = [0x3000, 0x3000, 0x3000, 0];
  let drawn_in: Vec<((u32, u32), [u16; 4])> = (0..SIZE.1)
    .flat_map(|y| (0..SIZE.0).map(move |x| ((x, y), added)))
    .collect();
  let mut tiles: ScreenTiles = ScreenTiles::default();

  tiles.cover_hull(Mat4::IDENTITY, &[Vec3::new(0.1, -0.25, 0.5), Vec3::new(0.9, -0.8, 0.5)]);
  tiles.cover_hull(
    Mat4::IDENTITY,
    &[Vec3::new(-0.9, -0.95, 0.5), Vec3::new(0.9, -0.95, 0.5)],
  );

  let rects: Vec<RenderRect> = tiles.get_rects(SIZE);

  assert_eq!(rects.len(), 2);
  assert!(!rects[0].height.is_multiple_of(DisplayBlendPass::WORKGROUP));

  let once: [u16; 4] = lay(&gpu, &shaders, &drawn_in, &ScreenTiles::new_whole())[0];
  let laid: Texels = lay(&gpu, &shaders, &drawn_in, &tiles);

  assert_eq!(
    list_changed(&laid).len() as u32,
    rects.iter().map(|rect| rect.width * rect.height).sum::<u32>()
  );
  assert!(laid.iter().all(|texel| *texel == SCENE || *texel == once));
}

#[test]
fn looks_only_in_the_screen_tiles_it_is_given() {
  let Some(context) = create_test_context("to blend with") else {
    return;
  };
  let shaders: ShaderLibrary = ShaderLibrary::default();
  let gpu: GpuState = build_test_gpu(context, &shaders).unwrap();
  let covered: [u16; 4] = [0, 0, 0, ONE];
  let corner: Vec2 = Vec2::new(0.5, -0.5);
  let mut tiles: ScreenTiles = ScreenTiles::default();

  // The middle of the lower right quarter, in clip space as the identity projects it.
  tiles.cover_hull(Mat4::IDENTITY, &[corner.extend(0.5), corner.extend(0.5)]);

  let laid: Texels = lay(&gpu, &shaders, &[((4, 4), covered), ((48, 27), covered)], &tiles);

  assert_eq!(list_changed(&laid), BTreeSet::from([(48, 27)]));
}
