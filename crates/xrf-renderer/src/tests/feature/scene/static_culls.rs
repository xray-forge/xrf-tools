use std::sync::Arc;

use xrf_math::glam;
use xrf_math::glam::{Mat4, Vec3, Vec4};
use xrf_renderer_core::{
  FrameGraph, GraphBindings, GraphCompileOptions, GraphDeclaration, GraphRuntime, ProxyAllocator, StorageArrayMut,
};
use xrf_visual::SectorSurface;

use crate::camera::camera_view::CameraView;
use crate::contract::view::render_view_options::RenderViewOptions;
use crate::contract::viewport::render_rect::RenderRect;
use crate::feature::lighting::shadows::cascades::cascade_culls::CascadeCulls;
use crate::feature::lighting::shadows::cascades::sun_shadow_map_parameters::SunShadowMapParameters;
use crate::feature::scene::statics::cull::cascade_cull_parameters::CascadeCullParameters;
use crate::feature::scene::statics::cull::shadow_cull::ShadowCull;
use crate::feature::scene::statics::cull::static_cull_parameters::StaticCullParameters;
use crate::feature::scene::statics::cull::static_cull_uniform::StaticCullUniform;
use crate::feature::scene::statics::statics_feature::StaticsFeature;
use crate::frame::frame_encoder::FrameEncoder;
use crate::frame::static_scene_handles::StaticSceneHandles;
use crate::frame::targets::view_target_handles::ViewTargetHandles;
use crate::frame::targets::view_target_uses::ViewTargetUses;
use crate::frame::targets::view_targets::ViewTargets;
use crate::host::level::spawn::model::static_model_mobility::StaticModelMobility;
use crate::host::level::spawn::model::static_model_place::StaticModelPlace;
use crate::host::render_asset_source::RenderAssetSource;
use crate::pass::level_passes::LevelPasses;
use crate::pass::view::camera_uniform::CameraUniform;
use crate::pass::view::view_binding::ViewBinding;
use crate::scene::level::view::record::lighting_handles::LightingHandles;
use crate::scene::level::view::record::view_record::ViewRecord;
use crate::scene::static_scene::draw::static_cull_scratch::StaticCullScratch;
use crate::scene::static_scene::geometry::vertex::static_layout::StaticLayout;
use crate::scene::static_scene::item::model::static_model::StaticModel;
use crate::scene::static_scene::item::model::static_model_part::StaticModelPart;
use crate::scene::static_scene::item::static_item_context::StaticItemContext;
use crate::scene::static_scene::static_scene::StaticScene;
use crate::shader::shader_library::ShaderLibrary;
use crate::tests::support::test_context::create_test_context;
use crate::tests::support::test_gpu::build_test_gpu;
use crate::tests::support::test_source::EmptySource;
use crate::thread::gpu::gpu_state::GpuState;

const WIDTH: u32 = 256;
const HEIGHT: u32 = 192;

fn create_model() -> StaticModel {
  StaticModel {
    words: vec![0; StaticLayout::STRIDE as usize * 3],
    indices: vec![0, 1, 2],
    parts: vec![StaticModelPart {
      indices: (0, 3),
      clusters: vec![(0, 1, Vec4::new(0.0, 0.0, 0.0, 1.0))],
      surface: SectorSurface {
        shader_id: 0,
        shader_name: Some(String::from("models/part")),
        texture_name: Some(String::from("test")),
        hemi: None,
      },
      descriptor: None,
    }],
    sphere: Vec4::new(0.0, 0.0, 0.0, 1.0),
    bounds: [Vec3::splat(-1.0), Vec3::ONE],
    skin: None,
  }
}

struct TestView {
  camera: CameraView,
  binding: ViewBinding,
  targets: ViewTargets,
  statics: StaticsFeature,
}

impl TestView {
  fn new(gpu: &GpuState, look: Vec3) -> Self {
    let device: &wgpu::Device = &gpu.context.device;
    let mut statics: StaticsFeature = StaticsFeature::new(device);

    statics.fit(device, (WIDTH, HEIGHT));

    Self {
      camera: CameraView::new(
        Vec3::ZERO,
        glam::camera::rh::view::look_at_mat4(Vec3::ZERO, look, Vec3::Y),
        60.0,
        WIDTH as f32 / HEIGHT as f32,
        0.1,
        1000.0,
      ),
      binding: ViewBinding::new(device, &gpu.view_layout),
      targets: ViewTargets::new(device, WIDTH, HEIGHT),
      statics,
    }
  }

  fn prepare(&mut self, device: &wgpu::Device, scene: &StaticScene, encoder: &mut FrameEncoder) {
    self.statics.prepare(
      device,
      scene,
      &RenderViewOptions::default(),
      &self.camera,
      (WIDTH, HEIGHT),
    );
    self.binding.write(
      encoder,
      &CameraUniform::new(
        &self.camera,
        RenderRect {
          x: 0,
          y: 0,
          width: WIDTH,
          height: HEIGHT,
        },
        Vec4::ONE,
      ),
    );
  }
}

// Draws every view in one frame graph, as a frame draws the viewports of one level; answers the last view's cull
// counts: clusters and triangles kept, then occluded.
fn draw_views(
  gpu: &GpuState,
  shaders: &ShaderLibrary,
  scene: &mut StaticScene,
  views: &mut [&mut TestView],
) -> [u32; 4] {
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&gpu.context.device, &gpu.context.queue);
  let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));

  // Once a frame before any view culls, as `LevelScene::advance` does.
  scene.prepare_draws(device, queue, &mut encoder);

  let scene: &StaticScene = scene;

  for view in views.iter_mut() {
    view.prepare(device, scene, &mut encoder);
  }

  queue.submit([encoder.finish().0]);

  let passes: LevelPasses<'_> = gpu.get_level_passes(shaders);
  let exposure: wgpu::Buffer = device.create_buffer(&wgpu::BufferDescriptor {
    label: Some("static culls test exposure"),
    size: 256,
    usage: wgpu::BufferUsages::STORAGE,
    mapped_at_creation: false,
  });
  let mut runtime: GraphRuntime = GraphRuntime::new(device, queue);

  {
    let mut graph: FrameGraph<'_> = FrameGraph::new();
    let mut bindings: GraphBindings<'_> = GraphBindings::new();

    for view in views.iter() {
      let statics: StaticSceneHandles = view
        .statics
        .import(
          GraphDeclaration::new(&mut graph, &mut bindings, &mut runtime),
          scene,
          &bytemuck::Zeroable::zeroed(),
        )
        .expect("the view's pyramid is made");
      let handles: ViewTargetHandles = ViewTargetHandles::import(
        &mut graph,
        &mut bindings,
        &view.targets,
        ViewTargetUses::default(),
        &view.targets.light,
      );
      let none = bindings.import_view(&mut graph, "static culls test none", &view.targets.light);
      let lit: LightingHandles<'_> = LightingHandles {
        lighting: runtime.push_uniform(&bytemuck::Zeroable::zeroed()),
        exposure: bindings.import_buffer(&mut graph, "static culls test exposure", &exposure),
        material_lut: bindings.import_view(&mut graph, "material table", &passes.lighting.table.view),
        brdf_table: bindings.import_view(&mut graph, "brdf table", &passes.lighting.brdf_table.view),
        lut_sampler: &passes.lighting.table.sampler,
        sun_maps: SunShadowMapParameters {
          cascades: bindings.import_view(&mut graph, "sun shadow maps", passes.lighting.sun.get_unshadowed()),
        },
        shadows: runtime.push_uniform(&bytemuck::Zeroable::zeroed()),
        shadow_compare: passes.lighting.sun.get_compare(),
      };

      view.statics.add_gbuffer_passes(
        GraphDeclaration::new(&mut graph, &mut bindings, &mut runtime),
        ViewRecord {
          passes,
          view: &view.binding,
          textures: gpu.textures.get_bind_group(),
          handles,
          statics,
          cull: view.statics.get_cull(),
          lit,
          unlit: none,
          untraced: none,
          no_ends: none,
        },
      );
    }

    let commands: Vec<wgpu::CommandBuffer> = graph
      .compile(&GraphCompileOptions::default())
      .unwrap()
      .execute((device, queue), &mut runtime, &bindings)
      .unwrap()
      .commands;

    queue.submit(commands);
  }

  let readback: wgpu::Buffer = device.create_buffer(&wgpu::BufferDescriptor {
    label: Some("static culls test counts"),
    size: 16,
    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
    mapped_at_creation: false,
  });
  let mut encoder: wgpu::CommandEncoder = device.create_command_encoder(&Default::default());

  let args: &wgpu::Buffer = views
    .last()
    .and_then(|view| view.statics.get_camera_args())
    .expect("the last view culled");

  encoder.copy_buffer_to_buffer(args, StaticCullScratch::STATS_OFFSET, &readback, 0, 16);
  queue.submit([encoder.finish()]);
  readback.slice(..).map_async(wgpu::MapMode::Read, |_| ());
  device.poll(wgpu::PollType::wait_indefinitely()).unwrap();

  let counts: [u32; 4] = bytemuck::pod_read_unaligned(&readback.slice(..).get_mapped_range().unwrap());

  counts
}

/// Culls `scene` into a shadow of `kind` from `view`, returning the kept clusters.
fn cull_shadow(
  gpu: &GpuState,
  shaders: &ShaderLibrary,
  scene: &mut StaticScene,
  view: &mut TestView,
  kind: ShadowCull,
) -> u32 {
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&gpu.context.device, &gpu.context.queue);
  let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));

  scene.prepare_draws(device, queue, &mut encoder);

  let scene: &StaticScene = scene;
  // A shadow view's own, its arguments read back.
  let buffer = |label: &'static str, size: u64, usage: wgpu::BufferUsages| {
    device.create_buffer(&wgpu::BufferDescriptor {
      label: Some(label),
      size,
      usage: wgpu::BufferUsages::STORAGE | usage,
      mapped_at_creation: false,
    })
  };
  let shadow_lists: wgpu::Buffer = buffer(
    "static culls test shadow lists",
    scene.cull.get_list_bytes(),
    wgpu::BufferUsages::empty(),
  );
  let shadow_args: wgpu::Buffer = buffer(
    "static culls test shadow arguments",
    StaticCullScratch::ARGS_SIZE,
    wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC,
  );
  let shadow: ViewBinding = ViewBinding::new(device, &gpu.view_layout);

  view.prepare(device, scene, &mut encoder);
  scene.cull.reset_args(&mut encoder, &shadow_args);
  shadow.write(
    &mut encoder,
    &CameraUniform::new(
      &view.camera,
      RenderRect {
        x: 0,
        y: 0,
        width: WIDTH,
        height: HEIGHT,
      },
      Vec4::ONE,
    ),
  );
  queue.submit([encoder.finish().0]);

  let passes: LevelPasses<'_> = gpu.get_level_passes(shaders);
  let mut runtime: GraphRuntime = GraphRuntime::new(device, queue);

  {
    let mut graph: FrameGraph<'_> = FrameGraph::new();
    let mut bindings: GraphBindings<'_> = GraphBindings::new();
    let statics: StaticSceneHandles = view
      .statics
      .import(
        GraphDeclaration::new(&mut graph, &mut bindings, &mut runtime),
        scene,
        &bytemuck::Zeroable::zeroed(),
      )
      .expect("the view's pyramid is made");
    let lists = bindings.import_buffer(&mut graph, "static culls test shadow lists", &shadow_lists);
    let args = bindings.import_buffer(&mut graph, "static culls test shadow arguments", &shadow_args);
    let cull: StaticCullParameters =
      statics.get_cull_parameters(StorageArrayMut::new(lists), StorageArrayMut::new(args));
    let params: &StaticCullUniform = view.statics.get_cull();
    let shadow: &ViewBinding = &shadow;

    graph
      .add_compute_pass("static culls test shadow cull")
      .parameters(&cull)
      .record(move |context| passes.scene.cull.record_shadow(context, shadow, &cull, params, kind));

    let commands: Vec<wgpu::CommandBuffer> = graph
      .compile(&GraphCompileOptions::default())
      .unwrap()
      .execute((device, queue), &mut runtime, &bindings)
      .unwrap()
      .commands;

    queue.submit(commands);
  }

  let readback: wgpu::Buffer = device.create_buffer(&wgpu::BufferDescriptor {
    label: Some("static culls test shadow counts"),
    size: 16,
    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
    mapped_at_creation: false,
  });
  let mut encoder: wgpu::CommandEncoder = device.create_command_encoder(&Default::default());

  encoder.copy_buffer_to_buffer(&shadow_args, StaticCullScratch::STATS_OFFSET, &readback, 0, 16);
  queue.submit([encoder.finish()]);
  readback.slice(..).map_async(wgpu::MapMode::Read, |_| ());
  device.poll(wgpu::PollType::wait_indefinitely()).unwrap();

  let counts: [u32; 4] = bytemuck::pod_read_unaligned(&readback.slice(..).get_mapped_range().unwrap());

  counts[0]
}

/// Culls `scene` into a sun cascade's cut from each of `views` at once, as a frame culls its cascades, the first view's
/// levels of detail shared, each cut keeping only what the camera sees where `received` says; returns each cut's kept
/// clusters.
fn cull_cascades(
  gpu: &GpuState,
  shaders: &ShaderLibrary,
  scene: &mut StaticScene,
  views: &mut [TestView],
  received: &[bool],
) -> Vec<u32> {
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&gpu.context.device, &gpu.context.queue);
  let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));

  scene.prepare_draws(device, queue, &mut encoder);

  let scene: &StaticScene = scene;
  let mut culls: CascadeCulls = CascadeCulls::new(device);
  let rect: RenderRect = RenderRect {
    x: 0,
    y: 0,
    width: WIDTH,
    height: HEIGHT,
  };

  culls.begin(scene.cull.get_list_bytes());

  for (view, &is_received) in views.iter_mut().zip(received) {
    view.prepare(device, scene, &mut encoder);

    let slot: u32 = culls.add(
      &mut encoder,
      &scene.cull,
      &CameraUniform::new(&view.camera, rect, Vec4::ONE),
    );

    culls.set_received(slot, is_received);
  }

  culls.reserve(device, &mut encoder);
  queue.submit([encoder.finish().0]);

  let passes: LevelPasses<'_> = gpu.get_level_passes(shaders);
  let mut runtime: GraphRuntime = GraphRuntime::new(device, queue);
  let first: &TestView = &views[0];

  {
    let mut graph: FrameGraph<'_> = FrameGraph::new();
    let mut bindings: GraphBindings<'_> = GraphBindings::new();
    let statics: StaticSceneHandles = first
      .statics
      .import(
        GraphDeclaration::new(&mut graph, &mut bindings, &mut runtime),
        scene,
        &bytemuck::Zeroable::zeroed(),
      )
      .expect("the view's pyramid is made");
    let lists = bindings.import_buffer(&mut graph, "static culls test cascade lists", culls.get_lists());
    let args = bindings.import_buffer(&mut graph, "static culls test cascade arguments", culls.get_args());
    let cull: StaticCullParameters = statics.get_cull_parameters(
      StorageArrayMut::new_range(lists, 0, culls.get_lists_size()),
      StorageArrayMut::new(args),
    );
    let cascades: CascadeCullParameters = CascadeCullParameters {
      cascades: runtime.push_uniform(culls.get_uniform()),
    };
    let params: &StaticCullUniform = first.statics.get_cull();

    graph
      .add_compute_pass("static culls test cascade cull")
      .parameters(&cull)
      .parameters(&cascades)
      .record(move |context| passes.scene.cull.record_cascades(context, &cull, &cascades, params));

    let commands: Vec<wgpu::CommandBuffer> = graph
      .compile(&GraphCompileOptions::default())
      .unwrap()
      .execute((device, queue), &mut runtime, &bindings)
      .unwrap()
      .commands;

    queue.submit(commands);
  }

  let readback: wgpu::Buffer = device.create_buffer(&wgpu::BufferDescriptor {
    label: Some("static culls test cascade counts"),
    size: 16 * u64::from(culls.get_count()),
    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
    mapped_at_creation: false,
  });
  let mut encoder: wgpu::CommandEncoder = device.create_command_encoder(&Default::default());

  for slot in 0..culls.get_count() {
    encoder.copy_buffer_to_buffer(
      culls.get_args(),
      culls.get_args_offset(slot) + StaticCullScratch::STATS_OFFSET,
      &readback,
      16 * u64::from(slot),
      16,
    );
  }

  queue.submit([encoder.finish()]);
  readback.slice(..).map_async(wgpu::MapMode::Read, |_| ());
  device.poll(wgpu::PollType::wait_indefinitely()).unwrap();

  let counts: Vec<u32> = bytemuck::cast_slice(&readback.slice(..).get_mapped_range().unwrap()).to_vec();

  counts.chunks(4).map(|cut| cut[0]).collect()
}

// A frame's cascades are culled together, each cluster read once for every cut: each cut keeps what its own cull keeps,
// into its own range.
#[test]
fn a_cull_of_every_cascade_keeps_for_each_cut_what_its_own_cull_keeps() {
  let Some(context) = create_test_context("to draw with") else {
    return;
  };
  let shaders: ShaderLibrary = ShaderLibrary::default();
  let mut gpu: GpuState = build_test_gpu(context, &shaders).unwrap();
  let scope: wgpu::ErrorScopeGuard = gpu.context.device.push_error_scope(wgpu::ErrorFilter::Validation);
  let source: Arc<dyn RenderAssetSource> = Arc::new(EmptySource);
  let mut scene: StaticScene = StaticScene::new(&gpu.context.device, &gpu.context.queue);
  let mut models = ProxyAllocator::new();
  let mut objects = ProxyAllocator::new();
  let model = models.allocate();

  {
    let GpuState { context, textures, .. } = &mut gpu;
    let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
    let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));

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

    // Two static objects ahead along `x`, a movable one between them, and one static object behind.
    for (object, x, mobility) in [
      (1u32, 3.0, StaticModelMobility::Static),
      (2, 6.0, StaticModelMobility::Movable),
      (3, 9.0, StaticModelMobility::Static),
      (4, -6.0, StaticModelMobility::Static),
    ] {
      let place: StaticModelPlace = StaticModelPlace {
        object,
        transform: Mat4::from_translation(Vec3::new(x, 0.0, 0.0)),
        lighting: None,
        group: 0,
        mobility,
      };

      scene
        .add_object(device, queue, objects.allocate(), model, &place)
        .unwrap();
    }

    queue.submit([encoder.finish().0]);
  }

  let mut views: [TestView; 3] = [
    TestView::new(&gpu, Vec3::X),
    TestView::new(&gpu, Vec3::NEG_X),
    TestView::new(&gpu, Vec3::X),
  ];
  let alone: Vec<u32> = views
    .iter_mut()
    .map(|view| cull_shadow(&gpu, &shaders, &mut scene, view, ShadowCull::Cascade))
    .collect();

  assert_eq!(
    alone,
    [2, 1, 2],
    "each view's own cull keeps the static objects it looks at"
  );
  assert_eq!(
    cull_cascades(&gpu, &shaders, &mut scene, &mut views, &[false, false, true]),
    alone,
    "a cut keeping only what the camera sees drops no caster but a tree"
  );

  gpu.context.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();

  assert!(pollster::block_on(scope.pop()).is_none());
}

// A shadow kept across frames hears of no transform update, so it must hold nothing movable: the movable rows are
// culled apart, into the movable rows' own lists drawn over it every frame.
#[test]
fn a_kept_shadow_leaves_the_movable_rows_to_the_movable_cull() {
  let Some(context) = create_test_context("to draw with") else {
    return;
  };
  let shaders: ShaderLibrary = ShaderLibrary::default();
  let mut gpu: GpuState = build_test_gpu(context, &shaders).unwrap();
  let scope: wgpu::ErrorScopeGuard = gpu.context.device.push_error_scope(wgpu::ErrorFilter::Validation);
  let source: Arc<dyn RenderAssetSource> = Arc::new(EmptySource);
  let mut scene: StaticScene = StaticScene::new(&gpu.context.device, &gpu.context.queue);
  let mut models = ProxyAllocator::new();
  let mut objects = ProxyAllocator::new();
  let model = models.allocate();

  {
    let GpuState { context, textures, .. } = &mut gpu;
    let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
    let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));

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

    // Two static objects ahead along `x` and one movable between them.
    for (object, mobility) in [
      (1u32, StaticModelMobility::Static),
      (2, StaticModelMobility::Movable),
      (3, StaticModelMobility::Static),
    ] {
      let place: StaticModelPlace = StaticModelPlace {
        object,
        transform: Mat4::from_translation(Vec3::new(object as f32 * 3.0, 0.0, 0.0)),
        lighting: None,
        group: 0,
        mobility,
      };

      scene
        .add_object(device, queue, objects.allocate(), model, &place)
        .unwrap();
    }

    queue.submit([encoder.finish().0]);
  }

  let mut view: TestView = TestView::new(&gpu, Vec3::X);
  let mut kept = |kind: ShadowCull| cull_shadow(&gpu, &shaders, &mut scene, &mut view, kind);

  assert_eq!(
    kept(ShadowCull::Cascade),
    2,
    "a cascade's kept layer holds what is static"
  );
  assert_eq!(kept(ShadowCull::LightFace), 2, "a lamp's kept face too");
  assert_eq!(
    kept(ShadowCull::Movable),
    1,
    "the movable rows' cull keeps the movable object alone"
  );

  gpu.context.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();

  assert!(pollster::block_on(scope.pop()).is_none());
}

// A first-person object stands in the eye's space, so no frustum or occluder of the world's culls it: it is drawn whole
// whichever way the view looks, and no shadow keeps it.
#[test]
fn draws_a_first_person_object_whole_and_casts_no_shadow() {
  let Some(context) = create_test_context("to draw with") else {
    return;
  };
  let shaders: ShaderLibrary = ShaderLibrary::default();
  let mut gpu: GpuState = build_test_gpu(context, &shaders).unwrap();
  let scope: wgpu::ErrorScopeGuard = gpu.context.device.push_error_scope(wgpu::ErrorFilter::Validation);
  let source: Arc<dyn RenderAssetSource> = Arc::new(EmptySource);
  let mut scene: StaticScene = StaticScene::new(&gpu.context.device, &gpu.context.queue);
  let mut models = ProxyAllocator::new();
  let mut objects = ProxyAllocator::new();
  let model = models.allocate();

  {
    let GpuState { context, textures, .. } = &mut gpu;
    let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
    let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));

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

    let place: StaticModelPlace = StaticModelPlace {
      object: 1,
      transform: Mat4::from_translation(Vec3::new(3.0, 0.0, 0.0)),
      lighting: None,
      group: 0,
      mobility: StaticModelMobility::FirstPerson,
    };

    scene
      .add_object(device, queue, objects.allocate(), model, &place)
      .unwrap();
    scene.prepare_draws(device, queue, &mut encoder);
    queue.submit([encoder.finish().0]);
  }

  let mut behind: TestView = TestView::new(&gpu, Vec3::NEG_X);
  let seen: [u32; 4] = draw_views(&gpu, &shaders, &mut scene, &mut [&mut behind]);

  assert!(seen[0] > 0, "drawn whole: {seen:?}");

  let mut kept = |kind: ShadowCull| cull_shadow(&gpu, &shaders, &mut scene, &mut behind, kind);

  assert_eq!(kept(ShadowCull::Cascade), 0);
  assert_eq!(kept(ShadowCull::Movable), 0);

  gpu.context.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();

  assert!(pollster::block_on(scope.pop()).is_none());
}

#[test]
fn a_second_view_of_a_shared_scene_counts_its_own_cull_alone() {
  let Some(context) = create_test_context("to draw with") else {
    return;
  };
  let shaders: ShaderLibrary = ShaderLibrary::default();
  let mut gpu: GpuState = build_test_gpu(context, &shaders).unwrap();
  let scope: wgpu::ErrorScopeGuard = gpu.context.device.push_error_scope(wgpu::ErrorFilter::Validation);
  let source: Arc<dyn RenderAssetSource> = Arc::new(EmptySource);
  let mut scene: StaticScene = StaticScene::new(&gpu.context.device, &gpu.context.queue);
  let mut models = ProxyAllocator::new();
  let mut objects = ProxyAllocator::new();
  let model = models.allocate();

  {
    let GpuState { context, textures, .. } = &mut gpu;
    let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
    let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));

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

    // Ahead along `x`: seen looking along `x`, not looking back.
    for object in 1..=3u32 {
      let place: StaticModelPlace = StaticModelPlace {
        object,
        transform: Mat4::from_translation(Vec3::new(object as f32 * 3.0, 0.0, 0.0)),
        lighting: None,
        group: 0,
        mobility: StaticModelMobility::Static,
      };

      scene
        .add_object(device, queue, objects.allocate(), model, &place)
        .unwrap();
    }

    scene.prepare_draws(device, queue, &mut encoder);
    queue.submit([encoder.finish().0]);
  }

  let mut ahead: TestView = TestView::new(&gpu, Vec3::X);
  let mut behind: TestView = TestView::new(&gpu, Vec3::NEG_X);

  let seen_ahead: [u32; 4] = draw_views(&gpu, &shaders, &mut scene, &mut [&mut ahead]);
  let seen_behind: [u32; 4] = draw_views(&gpu, &shaders, &mut scene, &mut [&mut behind]);
  let seen_after: [u32; 4] = draw_views(&gpu, &shaders, &mut scene, &mut [&mut ahead, &mut behind]);

  assert!(seen_ahead[0] > 0, "the view ahead sees the models: {seen_ahead:?}");
  assert_eq!(seen_behind[0], 0, "the view behind sees none: {seen_behind:?}");
  assert_eq!(seen_after, seen_behind, "the second view counts its own cull alone");

  gpu.context.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();

  assert!(pollster::block_on(scope.pop()).is_none());
}
