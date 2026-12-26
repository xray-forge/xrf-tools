use std::sync::Arc;

use xrf_math::glam;
use xrf_math::glam::{Mat4, Vec3, Vec4};
use xrf_renderer_contract::{
  CameraView, RENDER_MAX_SHADOW_CASCADES, RenderAssetSource, RenderModel, RenderObject, RenderRect, RenderViewOptions,
  StaticLayout, StaticMeshCluster, StaticModel, StaticModelMobility, StaticModelPart, StaticModelPlace,
};
use xrf_renderer_core::{
  FrameGraph, GraphBindings, GraphCompileOptions, GraphDeclaration, GraphRuntime, ProxyAllocator, ProxyHandle,
};
use xrf_testing::TestSkip;
use xrf_visual::SectorSurface;

use crate::feature::lighting::shadows::cascade_target::CascadeTarget;
use crate::feature::lighting::shadows::cascades::sun_shadow_maps::SunShadowMaps;
use crate::feature::scene::drawable::movable::movable_cut::MovableCut;
use crate::feature::scene::drawable::movable::movable_shadow_casters::MovableShadowCasters;
use crate::feature::scene::statics::cull::shadow_cull::ShadowCull;
use crate::feature::scene::statics::cull::shadow_cull_handles::ShadowCullHandles;
use crate::feature::scene::statics::cull::shadow_culls::ShadowCulls;
use crate::feature::scene::statics::statics_feature::StaticsFeature;
use crate::frame::frame_encoder::FrameEncoder;
use crate::frame::static_scene_handles::StaticSceneHandles;
use crate::pass::level_passes::LevelPasses;
use crate::pass::view::camera_uniform::CameraUniform;
use crate::pass::view::view_binding::ViewBinding;
use crate::scene::static_scene::item::static_item_context::StaticItemContext;
use crate::scene::static_scene::static_scene::StaticScene;
use crate::shader::shader_library::ShaderLibrary;
use crate::tests::support::test_context::create_test_context;
use crate::tests::support::test_gpu::build_test_gpu;
use crate::tests::support::test_source::EmptySource;
use crate::thread::gpu::gpu_state::GpuState;

const RESOLUTION: u32 = 64;

fn create_model() -> StaticModel {
  let words: Vec<u32> = [[-12.0_f32, 0.0, -6.0], [12.0, 0.0, -6.0], [0.0, 0.0, 12.0]]
    .into_iter()
    .flat_map(|position| {
      let mut words: [u32; StaticLayout::STRIDE as usize] = [0; StaticLayout::STRIDE as usize];

      for (word, axis) in words[StaticLayout::POSITION..].iter_mut().zip(position) {
        *word = axis.to_bits();
      }

      words
    })
    .collect();
  let sphere: Vec4 = Vec4::new(0.0, 0.0, 0.0, 14.0);

  StaticModel {
    words,
    indices: vec![0, 1, 2],
    parts: vec![StaticModelPart {
      indices: 0..3,
      clusters: vec![StaticMeshCluster {
        first_index: 0,
        triangles: 1,
        sphere,
      }],
      surface: SectorSurface {
        shader_id: 0,
        shader_name: Some(String::from("models/part")),
        texture_name: Some(String::from("test")),
        hemi: None,
      },
      descriptor: None,
    }],
    sphere,
    bounds: [Vec3::new(-12.0, -1.0, -6.0), Vec3::new(12.0, 1.0, 12.0)],
    skin: None,
  }
}

fn create_map_view() -> CameraView {
  let eye: Vec3 = Vec3::Y * 5.0;

  CameraView::new_orthographic(
    eye,
    glam::camera::rh::view::look_at_mat4(eye, Vec3::ZERO, Vec3::Z),
    (2.0, 2.0),
    0.0,
    20.0,
  )
}

fn cast_from(gpu: &mut GpuState, shaders: &ShaderLibrary, height: f32) -> f32 {
  let (mut scene, view): (StaticScene, CameraView) = (stand_movable(gpu, height), create_map_view());
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&gpu.context.device, &gpu.context.queue);
  let size: (u32, u32) = (RESOLUTION, RESOLUTION);
  let maps: SunShadowMaps = SunShadowMaps::new_static(device, RESOLUTION, 1);
  let binding: ViewBinding = ViewBinding::new(device, &gpu.view_layout);
  let mut statics: StaticsFeature = StaticsFeature::new(device);
  let mut culls: ShadowCulls = ShadowCulls::new(device);
  let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));

  statics.fit(device, size);
  scene.prepare_draws(device, queue, &mut encoder);
  statics.prepare(device, &scene, &RenderViewOptions::default(), &view, size);
  binding.write(
    &mut encoder,
    &CameraUniform::new(
      &view,
      RenderRect {
        x: 0,
        y: 0,
        width: RESOLUTION,
        height: RESOLUTION,
      },
      Vec4::ONE,
    ),
  );
  culls.begin(scene.cull.get_list_bytes());

  let slot: u32 = culls
    .add(
      &mut encoder,
      &scene.cull,
      &MovableShadowCasters::get_frustum(&view).planes,
      ShadowCull::Movable,
    )
    .expect("the frame's first slot");

  culls.reserve(device);
  queue.submit([encoder.finish().0]);

  let passes: LevelPasses<'_> = gpu.get_level_passes(shaders);
  let mut runtime: GraphRuntime = GraphRuntime::new(device, queue);
  let mut graph: FrameGraph<'_> = FrameGraph::new();
  let mut bindings: GraphBindings<'_> = GraphBindings::new();
  let scene_handles: StaticSceneHandles = statics
    .import(
      GraphDeclaration::new(&mut graph, &mut bindings, &mut runtime),
      &scene,
      &bytemuck::Zeroable::zeroed(),
    )
    .expect("the view's pyramid is made");
  let cull_handles: ShadowCullHandles = culls.import(&mut graph, &mut bindings);

  culls.add_cull_pass(
    GraphDeclaration::new(&mut graph, &mut bindings, &mut runtime),
    &scene_handles,
    cull_handles,
    (&passes.scene.cull, statics.get_cull()),
  );

  let mut cuts: [Option<MovableCut>; RENDER_MAX_SHADOW_CASCADES] = [None; RENDER_MAX_SHADOW_CASCADES];

  cuts[0] = Some(MovableCut {
    args: cull_handles.args,
    offset: cull_handles.get_args_offset(slot),
    layouts: cull_handles.get_layout_draws(&scene_handles, slot),
  });

  let target: CascadeTarget<'_> = CascadeTarget {
    name: "movable shadow test",
    maps: bindings.import_view(&mut graph, "movable shadow test maps", &maps.view),
    layer: 0,
    load: wgpu::LoadOp::Clear(0.0),
    view: &binding,
  };

  MovableShadowCasters {
    passes,
    textures: gpu.textures.get_bind_group(None),
    cuts,
  }
  .add_pass(&mut graph, target);

  let commands: Vec<wgpu::CommandBuffer> = graph
    .compile(&GraphCompileOptions::default())
    .unwrap()
    .execute((device, queue), &mut runtime, &bindings)
    .unwrap()
    .commands;

  queue.submit(commands);

  read_middle(device, queue, &maps)
}

fn stand_movable(gpu: &mut GpuState, height: f32) -> StaticScene {
  let source: Arc<dyn RenderAssetSource> = Arc::new(EmptySource);
  let GpuState { context, textures, .. } = gpu;
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
  let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));
  let mut scene: StaticScene = StaticScene::new(device, queue);
  let model: ProxyHandle<RenderModel> = ProxyAllocator::new().allocate();
  let object: ProxyHandle<RenderObject> = ProxyAllocator::new().allocate();

  scene
    .add_model(
      &mut StaticItemContext {
        device,
        queue,
        encoder: &mut encoder,
        textures,
        source: &source,
      },
      model,
      &create_model(),
    )
    .unwrap();
  scene
    .add_object(
      device,
      queue,
      object,
      model,
      &StaticModelPlace {
        object: 1,
        transform: Mat4::from_translation(Vec3::Y * height),
        lighting: None,
        group: 0,
        mobility: StaticModelMobility::Movable,
      },
    )
    .unwrap();
  queue.submit([encoder.finish().0]);

  scene
}

fn read_middle(device: &wgpu::Device, queue: &wgpu::Queue, maps: &SunShadowMaps) -> f32 {
  let row_bytes: u32 = RESOLUTION * 4;
  let readback: wgpu::Buffer = device.create_buffer(&wgpu::BufferDescriptor {
    label: Some("movable shadow test depth"),
    size: u64::from(row_bytes * RESOLUTION),
    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
    mapped_at_creation: false,
  });
  let mut encoder: wgpu::CommandEncoder = device.create_command_encoder(&Default::default());

  encoder.copy_texture_to_buffer(
    maps.view.texture().as_image_copy(),
    wgpu::TexelCopyBufferInfo {
      buffer: &readback,
      layout: wgpu::TexelCopyBufferLayout {
        offset: 0,
        bytes_per_row: Some(row_bytes),
        rows_per_image: None,
      },
    },
    wgpu::Extent3d {
      width: RESOLUTION,
      height: RESOLUTION,
      depth_or_array_layers: 1,
    },
  );
  queue.submit([encoder.finish()]);
  readback.slice(..).map_async(wgpu::MapMode::Read, |_| ());
  device.poll(wgpu::PollType::wait_indefinitely()).unwrap();

  let texels: Vec<f32> = bytemuck::cast_slice(&readback.slice(..).get_mapped_range().unwrap()).to_vec();

  texels[(RESOLUTION * RESOLUTION / 2 + RESOLUTION / 2) as usize]
}

#[test]
fn a_movable_object_past_the_maps_near_plane_is_drawn_onto_it() {
  let Some(context) = create_test_context("to cast with") else {
    return;
  };

  if !context.device.features().contains(wgpu::Features::DEPTH_CLIP_CONTROL) {
    TestSkip::report(format_args!("'{}' does not clamp depth", context.adapter_name));

    return;
  }

  let shaders: ShaderLibrary = ShaderLibrary::default();
  let mut gpu: GpuState = build_test_gpu(context, &shaders).unwrap();
  let scope: wgpu::ErrorScopeGuard = gpu.context.device.push_error_scope(wgpu::ErrorFilter::Validation);

  for (height, depth, place) in [
    (0.0, 0.75, "within the map, where it stands"),
    (30.0, 1.0, "past its near plane, onto it"),
    (900.0, 1.0, "however far past it"),
    (-40.0, 0.0, "past its far plane, nowhere"),
  ] {
    let cast: f32 = cast_from(&mut gpu, &shaders, height);

    assert!((cast - depth).abs() < 1e-4, "{place}: {cast}");
  }

  assert!(pollster::block_on(scope.pop()).is_none());
}
