use std::sync::Arc;

use xrf_math::glam::{Mat4, Vec3};
use xrf_renderer_contract::{CameraView, RenderAssetSource, RenderGrassSettings, RenderLevelDetails};
use xrf_renderer_core::{
  FrameGraph, GraphBindings, GraphCompileOptions, GraphDeclaration, GraphRuntime, GraphTexture, PipelineCache,
};
use xrf_streaming::LoadWorkers;
use xrf_testing::TestSkip;
use xrf_visual::{DetailsDescription, DetailsModel, DetailsPackage, VisualSection};

use crate::context::gpu_context::GpuContext;
use crate::context::gpu_requirements::can_trace;
use crate::feature::lighting::shadows::cascade_target::CascadeTarget;
use crate::feature::lighting::shadows::cascades::sun_shadow_maps::SunShadowMaps;
use crate::feature::scene::grass::build::grass_planting::GrassPlanting;
use crate::feature::scene::grass::cards::grass_card_handles::GrassCardHandles;
use crate::feature::scene::grass::cards::grass_cards::GrassCards;
use crate::feature::scene::grass::cards::grass_shadow_casters::GrassShadowCasters;
use crate::feature::scene::grass::draw::grass_occlusion_parameters::GrassOcclusionParameters;
use crate::feature::scene::grass::grass_pass::GrassPass;
use crate::feature::scene::grass::grass_view::GrassView;
use crate::feature::scene::grass::grass_view_frame::GrassViewFrame;
use crate::feature::scene::grass::level::grass_level::GrassLevel;
use crate::feature::scene::grass::level::grass_source::GrassSource;
use crate::feature::scene::grass::level::grass_textures::GrassTextures;
use crate::feature::scene::statics::cull::static_occlusion_uniform::StaticOcclusionUniform;
use crate::feature::scene::wind::foliage_wind_values::FoliageWindValues;
use crate::feature::view::view_feature::ViewFeature;
use crate::feature::weather::wet::puddles::grass_puddles_uniform::GrassPuddlesUniform;
use crate::frame::targets::depth_pyramid::DepthPyramid;
use crate::frame::targets::view_target_handles::ViewTargetHandles;
use crate::frame::targets::view_target_uses::ViewTargetUses;
use crate::frame::targets::view_targets::ViewTargets;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::pass::view::view_binding::ViewBinding;
use crate::scene::level::level_grass::LevelGrass;
use crate::scene::texture::texture_cache::TextureCache;
use crate::shader::shader_library::ShaderLibrary;
use crate::tests::support::test_context::{create_own_test_context, create_test_context};
use crate::tests::support::test_source::EmptySource;
use crate::tests::support::test_time::frame_at;
use crate::tests::support::test_workers::create_workers;

/// Slots each way of the planted area about the origin, past any radius the tests ask for.
const GRID_SIDE: u32 = 128;

const MODEL_TRIANGLES: [usize; 2] = [3, 1];

/// Every cell of the grid is the same slot over flat ground at no height, over the same two triangles, one facing each
/// way.
fn create_details(models: usize) -> RenderLevelDetails {
  /// Stored words of `DetailSlot`, then its bin: base at zero, a metre high, the first model at full density in each
  /// corner, full light; then the same with the second model.
  const SLOT: [u32; 6] = [1000 | (10 << 12) | (0x3f << 26), 0xffff_ffff, 0xffff, 0, 0, 2];
  const SLOT_OF_TWO: [u32; 6] = [1000 | (10 << 12) | (1 << 26), 0xffff_ffff, 0xffff_ffff, 0, 0, 2];
  const EDGE: f32 = 1000.0;

  let positions: [[f32; 3]; 4] = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
  let uvs: [[f32; 2]; 4] = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
  let indices: [[u16; 3]; MODEL_TRIANGLES[0]] = [[0, 1, 2], [0, 2, 3], [0, 3, 1]];
  let grid: Vec<u32> = vec![1; (GRID_SIDE * GRID_SIDE) as usize];
  let bins: [u32; 2] = [0, 1];
  let ground: [[f32; 3]; 6] = [
    [-EDGE, 0.0, -EDGE],
    [EDGE, 0.0, -EDGE],
    [0.0, 0.0, EDGE],
    [-EDGE, 0.0, -EDGE],
    [0.0, 0.0, EDGE],
    [EDGE, 0.0, -EDGE],
  ];
  let mut buffer: Vec<u8> = Vec::new();
  let mut section = |bytes: &[u8]| -> VisualSection {
    let byte_offset: u32 = buffer.len() as u32;

    buffer.extend_from_slice(bytes);

    VisualSection {
      byte_offset,
      byte_length: bytes.len() as u32,
    }
  };
  let positions: VisualSection = section(bytemuck::cast_slice(&positions));
  let uvs: VisualSection = section(bytemuck::cast_slice(&uvs));
  let grid: VisualSection = section(bytemuck::cast_slice(&grid));
  let slots: VisualSection = section(bytemuck::cast_slice(if models > 1 { &SLOT_OF_TWO } else { &SLOT }));
  let bins: VisualSection = section(bytemuck::cast_slice(&bins));
  let triangles: VisualSection = section(bytemuck::cast_slice(&ground));
  let mut create_model = |triangles: usize| DetailsModel {
    texture: String::from("detail\\grass"),
    is_waving: true,
    min_scale: 0.5,
    max_scale: 1.0,
    height: 1.0,
    radius: 1.0,
    positions,
    uvs,
    indices: section(bytemuck::cast_slice(&indices[..triangles])),
  };
  let models: Vec<DetailsModel> = (0..models)
    .map(|index| create_model(MODEL_TRIANGLES[index % MODEL_TRIANGLES.len()]))
    .collect();
  let buffer_length: u32 = buffer.len() as u32;

  RenderLevelDetails {
    package: DetailsPackage {
      description: DetailsDescription {
        size_x: GRID_SIDE,
        size_z: GRID_SIDE,
        offset_x: (GRID_SIDE / 2).cast_signed(),
        offset_z: (GRID_SIDE / 2).cast_signed(),
        models,
        grid,
        slots,
        slot_count: 1,
        bins,
        triangles,
        buffer_length,
      },
      buffer,
    },
    surfaces: Vec::new(),
  }
}

struct GrassFrames {
  textures: TextureCache,
  assets: Arc<dyn RenderAssetSource>,
  view: ViewBinding,
  pass: GrassPass,
  targets: ViewTargets,
  pyramid: DepthPyramid,
  maps: SunShadowMaps,
  _puddles: wgpu::Texture,
  puddles_view: wgpu::TextureView,
  settings: RenderGrassSettings,
  is_reflection_asked: bool,
  camera: CameraView,
  runtime: GraphRuntime,
}

impl GrassFrames {
  fn create_level(&mut self, context: &GpuContext, models: usize) -> GrassLevel {
    let details: RenderLevelDetails = create_details(models);
    let textures: GrassTextures = GrassTextures::request(&details, &mut self.textures, &self.assets);

    GrassLevel::new(&context.device, &details, textures)
  }

  fn new(context: &GpuContext) -> Self {
    let device: &wgpu::Device = &context.device;
    let shaders: ShaderLibrary = ShaderLibrary::default();
    let cache: PipelineCache = PipelineCache::new();
    let source: PipelineSource<'_> = PipelineSource {
      cache: &cache,
      device,
      shaders: &shaders,
    };
    let textures: TextureCache = TextureCache::new(device, &context.queue, &create_workers());
    let view_layout: wgpu::BindGroupLayout = ViewBinding::create_layout(device);
    let puddles: wgpu::Texture = device.create_texture(&wgpu::TextureDescriptor {
      label: Some("grass test puddles"),
      size: wgpu::Extent3d {
        width: 1,
        height: 1,
        depth_or_array_layers: 1,
      },
      mip_level_count: 1,
      sample_count: 1,
      dimension: wgpu::TextureDimension::D2,
      format: wgpu::TextureFormat::Rgba32Float,
      usage: wgpu::TextureUsages::TEXTURE_BINDING,
      view_formats: &[],
      texture_binding_view_dimension: None,
    });

    Self {
      assets: Arc::new(EmptySource),
      view: ViewBinding::new(device, &view_layout),
      pass: GrassPass::new(source, &view_layout, textures.get_layout()).unwrap(),
      textures,
      targets: ViewTargets::new(device, 64, 48),
      pyramid: DepthPyramid::new(device, 64, 48),
      maps: SunShadowMaps::new(device, 64, 0),
      puddles_view: puddles.create_view(&wgpu::TextureViewDescriptor::default()),
      _puddles: puddles,
      settings: RenderGrassSettings {
        is_shadowed: true,
        ..RenderGrassSettings::default()
      },
      is_reflection_asked: false,
      camera: Self::create_camera(Vec3::new(0.0, 1.0, 0.0)),
      runtime: GraphRuntime::new(device, &context.queue),
    }
  }

  fn prepare(&self, context: &GpuContext, grass: &mut GrassView, level: &GrassLevel, frame: u32, traced: (bool, bool)) {
    grass.prepare(
      &context.device,
      Some(level),
      &self.settings,
      &GrassViewFrame {
        camera: &self.camera,
        discard_below: 0.0,
        time: frame_at(
          f64::from(frame) * 0.1,
          frame.checked_sub(1).map(|it| f64::from(it) * 0.1),
        ),
        is_windy: true,
        strength: 1.0,
        foliage: &FoliageWindValues::default(),
        puddles: (&self.puddles_view, GrassPuddlesUniform::default()),
        is_traced: traced.0,
        is_reflected: traced.1,
        is_reflection_asked: self.is_reflection_asked,
        cascade_reach: Some(40.0),
        slot_value: None,
        benders: &[],
      },
    );
  }

  fn draw(&mut self, context: &GpuContext, grass: &mut GrassView, level: &GrassLevel, frame: u32, is_reflected: bool) {
    let device: &wgpu::Device = &context.device;

    self.prepare(context, grass, level, frame, (false, is_reflected));

    {
      let (pass, textures): (&GrassPass, &TextureCache) = (&self.pass, &self.textures);
      let mut graph: FrameGraph<'_> = FrameGraph::new();
      let mut bindings: GraphBindings<'_> = GraphBindings::new();
      let handles: ViewTargetHandles = ViewTargetHandles::import(
        &mut graph,
        &mut bindings,
        &self.targets,
        ViewTargetUses::default(),
        &self.targets.light,
      );
      let source: GrassSource<'_> = GrassSource {
        pass,
        level: Some(level),
      };
      let planting: GrassPlanting = grass
        .add_planting(
          GraphDeclaration::new(&mut graph, &mut bindings, &mut self.runtime),
          source,
        )
        .expect("the grass is planted");
      let occlusion: GrassOcclusionParameters = GrassOcclusionParameters {
        pyramid: bindings.import_view(&mut graph, "grass test pyramid", &self.pyramid.view),
        occlusion: self
          .runtime
          .push_uniform(&<StaticOcclusionUniform as bytemuck::Zeroable>::zeroed()),
      };

      grass.add_cull(&mut graph, source, planting, occlusion);

      let cards: Option<GrassCardHandles> = grass.add_cards(
        GraphDeclaration::new(&mut graph, &mut bindings, &mut self.runtime),
        source,
        planting,
      );

      grass.add_draw(
        &mut graph,
        source,
        handles,
        planting,
        &self.view,
        textures.get_bind_group(None),
      );

      let casters: GrassShadowCasters<'_> = grass
        .get_shadow_casters(
          GraphDeclaration::new(&mut graph, &mut bindings, &mut self.runtime),
          source,
          textures.get_bind_group(None),
          cards,
        )
        .expect("the cards cast into the cascades");
      let cascades: GraphTexture = bindings.import_view(&mut graph, "grass test cascades", &self.maps.view);

      casters.add_pass(
        &mut graph,
        CascadeTarget {
          name: "grass test cascade",
          maps: cascades,
          layer: 0,
          load: wgpu::LoadOp::Load,
          view: &self.view,
        },
      );

      let compiled = graph.compile(&GraphCompileOptions::default()).unwrap();

      assert!(compiled.get_culled().is_empty(), "culled {:?}", compiled.get_culled());

      let commands: Vec<wgpu::CommandBuffer> = compiled
        .execute((device, &context.queue), &mut self.runtime, &bindings)
        .unwrap()
        .commands;

      context.queue.submit(commands);
    }

    grass.end_frame();
  }

  fn settle(&mut self, context: &GpuContext, grass: &mut GrassView, level: &GrassLevel, eye: Vec3) {
    const MOST_FRAMES: u32 = 32;

    self.camera = Self::create_camera(eye);

    for frame in 0..MOST_FRAMES {
      self.draw(context, grass, level, frame, true);
      // The cards' capacity follows what they asked for, read back once the frame is done.
      context.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();

      if !grass.is_card_rebuilt() {
        return;
      }
    }

    panic!("still laid out anew after {MOST_FRAMES} frames");
  }

  fn create_camera(eye: Vec3) -> CameraView {
    CameraView::new(eye, Mat4::IDENTITY, 60.0, 4.0 / 3.0, 0.2, 1000.0)
  }
}

#[derive(Debug, PartialEq)]
struct StoodCards {
  laid_out: Vec<bool>,
  standing: usize,
}

impl StoodCards {
  fn read(context: &GpuContext, grass: &GrassView) -> Self {
    let vertices: &wgpu::Buffer = &grass.get_cards().expect("cards stand").vertices;
    let bytes: Vec<u8> = read_buffer(context, vertices);
    let triangles: Vec<[[f32; 3]; 3]> = bytemuck::pod_collect_to_vec(&bytes);
    let laid_out: Vec<bool> = triangles.iter().map(|[first, ..]| !first[0].is_nan()).collect();
    let held: usize = laid_out.iter().filter(|is_held| **is_held).count();
    let mut tufts: [usize; 2] = [0; 2];

    for tuft in triangles[..held].chunk_by(|[foot, ..], [next, ..]| foot == next) {
      let model: usize = MODEL_TRIANGLES
        .iter()
        .position(|triangles| *triangles == tuft.len())
        .unwrap_or_else(|| panic!("a tuft of no model's triangles: {tuft:?}"));
      let [foot, ..] = tuft[0];
      let is_standing: bool = tuft[0] != [foot; 3];

      assert!(
        tuft.iter().enumerate().all(|(index, triangle)| {
          (*triangle != [foot; 3]) == is_standing && (!is_standing || !tuft[..index].contains(triangle))
        }),
        "a tuft stands each triangle once or none: {tuft:?}"
      );
      tufts[model] += 1;
    }

    assert!(!tufts.contains(&0), "tufts of each model: {tufts:?}");

    let standing: usize = triangles
      .iter()
      .filter(|[first, second, third]| !first[0].is_nan() && (first != second || first != third))
      .count();

    Self { laid_out, standing }
  }
}

fn read_buffer(context: &GpuContext, buffer: &wgpu::Buffer) -> Vec<u8> {
  let readback: wgpu::Buffer = context.device.create_buffer(&wgpu::BufferDescriptor {
    label: Some("grass test readback"),
    size: buffer.size(),
    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
    mapped_at_creation: false,
  });
  let mut encoder: wgpu::CommandEncoder = context.device.create_command_encoder(&Default::default());

  encoder.copy_buffer_to_buffer(buffer, 0, &readback, 0, buffer.size());
  context.queue.submit([encoder.finish()]);
  readback.slice(..).map_async(wgpu::MapMode::Read, |_| ());
  context.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();

  let bytes: Vec<u8> = readback.slice(..).get_mapped_range().unwrap().to_vec();

  bytes
}

#[test]
fn plants_draws_and_casts_the_grass_without_a_validation_error() {
  let Some(context) = create_test_context("to draw with") else {
    return;
  };
  let scope: wgpu::ErrorScopeGuard = context.device.push_error_scope(wgpu::ErrorFilter::Validation);
  let mut frames: GrassFrames = GrassFrames::new(&context);
  let level: GrassLevel = frames.create_level(&context, 1);
  let mut grass: GrassView = GrassView::new(&context.device);

  for frame in 0..2 {
    frames.draw(&context, &mut grass, &level, frame, false);
  }

  context.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();

  assert!(pollster::block_on(scope.pop()).is_none());
}

// A refit can neither add nor drop a triangle, so while the layout is kept its cards must include every tuft a view
// planted there would have. The same holds at a smaller radius, whose slots are in other cells of the same buffers.
#[test]
fn a_kept_layout_holds_the_same_triangles_and_every_tuft_that_comes_to_stand() {
  let Some(context) = create_test_context("to trace with") else {
    return;
  };

  if !can_trace(&context.device) {
    TestSkip::report("the adapter traces no rays");

    return;
  }

  let scope: wgpu::ErrorScopeGuard = context.device.push_error_scope(wgpu::ErrorFilter::Validation);
  let mut frames: GrassFrames = GrassFrames::new(&context);
  let level: GrassLevel = frames.create_level(&context, 2);
  let mut grass: GrassView = GrassView::new(&context.device);

  // Past the slots a frame plants, so a new ring takes several frames, and short of where a half planted ring asks for
  // less room, which alone would force a new layout.
  frames.settings.shadow_radius = 47.0;

  for radius in [120.0, 110.0] {
    frames.settings.radius = radius;
    frames.settle(&context, &mut grass, &level, Vec3::new(-0.9, 1.0, -0.9));

    let first: StoodCards = StoodCards::read(&context, &grass);

    assert!(first.standing > 0, "tufts stand at a radius of {radius}");

    for eye in [Vec3::new(0.9, 1.0, 0.9), Vec3::new(-0.9, 1.0, 0.9)] {
      let mut fresh: GrassView = GrassView::new(&context.device);

      frames.camera = GrassFrames::create_camera(eye);
      frames.draw(&context, &mut grass, &level, 1, true);

      assert!(!grass.is_card_rebuilt(), "within the slot at {eye}");

      let kept: StoodCards = StoodCards::read(&context, &grass);

      frames.settle(&context, &mut fresh, &level, eye);

      assert!(
        kept.laid_out == first.laid_out,
        "the same triangles at {eye}, radius {radius}"
      );
      assert_eq!(
        kept.standing,
        StoodCards::read(&context, &fresh).standing,
        "every tuft stands at {eye}, radius {radius}"
      );
    }
  }

  // Whether an unsubmitted frame changed the structure is unknown, so the cards are built again.
  grass.abandon_frame();

  assert!(grass.get_cards().is_none());
  assert!(pollster::block_on(scope.pop()).is_none());
}

#[test]
fn the_cards_stand_for_the_waters_trace_whether_or_not_they_shadow() {
  let Some(context) = create_test_context("to trace with") else {
    return;
  };

  if !can_trace(&context.device) {
    TestSkip::report("the adapter traces no rays");

    return;
  }

  let mut frames: GrassFrames = GrassFrames::new(&context);
  let level: GrassLevel = frames.create_level(&context, 1);
  let mut grass: GrassView = GrassView::new(&context.device);
  let whole: f32 = GrassCards::get_whole_reach(&frames.settings);
  let traced = |frames: &GrassFrames, grass: &mut GrassView, asked: (bool, bool)| -> (Option<u8>, f32) {
    frames.prepare(&context, grass, &level, 0, asked);

    (
      grass.get_trace_instance().map(|instance| instance.mask),
      grass.get_trace_uniform().card_reach,
    )
  };

  frames.settings.is_shadowed = false;

  assert_eq!(
    traced(&frames, &mut grass, (true, true)),
    (Some(GrassCards::REFLECTION_MASK), whole)
  );
  assert_eq!(traced(&frames, &mut grass, (true, false)), (None, 0.0));
  assert!(
    grass.get_cascade_reach().is_none(),
    "unshadowed cards cast into no cascade"
  );

  frames.settings.is_shadowed = true;

  assert_eq!(
    traced(&frames, &mut grass, (true, false)),
    (Some(GrassCards::REFLECTION_MASK | GrassCards::SHADOW_MASK), whole)
  );
  assert_eq!(traced(&frames, &mut grass, (false, false)), (None, 0.0));

  frames.settings.shadow_strength = 0.0;

  assert_eq!(
    traced(&frames, &mut grass, (true, false)),
    (None, 0.0),
    "a shadow taking no light stands no cards"
  );
}

// While no water shows, no cards are traced but they are kept; they are dropped once the water no longer asks for them.
#[test]
fn the_cards_are_kept_while_none_of_the_water_that_asks_for_them_shows() {
  let Some(context) = create_test_context("to trace with") else {
    return;
  };

  if !can_trace(&context.device) {
    TestSkip::report("the adapter traces no rays");

    return;
  }

  let mut frames: GrassFrames = GrassFrames::new(&context);
  let level: GrassLevel = frames.create_level(&context, 1);
  let mut grass: GrassView = GrassView::new(&context.device);

  frames.settings.is_shadowed = false;
  frames.prepare(&context, &mut grass, &level, 0, (true, true));

  let traced: Option<u32> = grass.get_cards().map(|cards| cards.capacity);

  assert!(traced.is_some(), "the water's trace stands the cards");

  frames.is_reflection_asked = true;
  frames.prepare(&context, &mut grass, &level, 1, (true, false));

  assert_eq!(
    grass.get_cards().map(|cards| cards.capacity),
    traced,
    "asked for, the cards are kept as they stand"
  );
  assert!(grass.get_trace_instance().is_none(), "unseen, the cards are not traced");
  assert_eq!(grass.get_trace_uniform().card_reach, 0.0);

  frames.is_reflection_asked = false;
  frames.prepare(&context, &mut grass, &level, 2, (true, false));

  assert_eq!(grass.get_cards().map(|cards| cards.capacity), None);
}

#[test]
fn a_replaced_grass_is_planted_again_and_drawn_without_a_validation_error() {
  let Some(context) = create_test_context("to draw with") else {
    return;
  };
  let scope: wgpu::ErrorScopeGuard = context.device.push_error_scope(wgpu::ErrorFilter::Validation);
  let mut frames: GrassFrames = GrassFrames::new(&context);
  let workers: LoadWorkers = create_workers();
  let mut scene: LevelGrass = LevelGrass::default();
  let mut grass: GrassView = GrassView::new(&context.device);
  let mut generations: Vec<u32> = Vec::new();

  for (frame, models) in [1, 1, 3, 3].into_iter().enumerate() {
    if frame % 2 == 0 {
      scene.replace(
        &context.device,
        &workers,
        Some(create_details(models)),
        &mut frames.textures,
        &frames.assets,
      );

      while scene.is_staged() {
        scene.take_staged();
        std::thread::yield_now();
      }
    }

    let level: &GrassLevel = scene.get_level().expect("the grass is posted");

    assert_eq!(level.model_count, models as u32);
    frames.draw(&context, &mut grass, level, frame as u32, false);
    assert_eq!(grass.get_trace_uniform().model_count, models as u32);
    generations.push(grass.get_generation());
  }

  assert_eq!(generations[0], generations[1], "the same grass is not planted again");
  assert!(generations[2] > generations[1], "a replaced grass is planted again");
  assert_eq!(generations[2], generations[3]);

  scene.replace(&context.device, &workers, None, &mut frames.textures, &frames.assets);

  assert!(scene.get_level().is_none());

  context.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();

  assert!(pollster::block_on(scope.pop()).is_none());
}

#[test]
fn the_next_view_plants_every_slot_again_in_the_ring_it_takes_over() {
  let Some(context) = create_test_context("to draw with") else {
    return;
  };
  let scope: wgpu::ErrorScopeGuard = context.device.push_error_scope(wgpu::ErrorFilter::Validation);
  let mut frames: GrassFrames = GrassFrames::new(&context);
  let level: GrassLevel = frames.create_level(&context, 1);
  let mut last: GrassView = GrassView::new(&context.device);

  frames.draw(&context, &mut last, &level, 0, false);

  let (generation, keys): (u32, wgpu::Buffer) = (last.get_generation(), last.get_build().unwrap().keys.clone());
  let mut next: GrassView = GrassView::new(&context.device);

  next.reuse_resources(last);
  frames.draw(&context, &mut next, &level, 1, false);

  assert_eq!(next.get_build().unwrap().keys, keys, "the ring is kept");
  assert!(next.get_generation() > generation, "every slot is planted again");

  context.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();

  assert!(pollster::block_on(scope.pop()).is_none());
}

#[test]
fn draws_nothing_of_the_grass_on_a_lost_gpu() {
  let Some(context) = create_own_test_context("to lose") else {
    return;
  };
  let mut frames: GrassFrames = GrassFrames::new(&context);
  let mut grass: GrassView = GrassView::new(&context.device);
  let take_in = |frames: &mut GrassFrames| frames.create_level(&context, 1);
  let level: GrassLevel = take_in(&mut frames);

  frames.draw(&context, &mut grass, &level, 0, false);
  context.device.destroy();
  frames.draw(&context, &mut grass, &level, 1, false);

  let level: GrassLevel = take_in(&mut frames);

  frames.draw(&context, &mut grass, &level, 2, false);

  // The loss is reported once the work submitted before it is done.
  let _ = context.device.poll(wgpu::PollType::wait_indefinitely());

  assert!(context.is_lost());
}
