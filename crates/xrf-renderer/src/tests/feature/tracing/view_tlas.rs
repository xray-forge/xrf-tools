use std::sync::Arc;

use xrf_math::glam::Vec3;
use xrf_renderer_contract::{RenderAssetSource, RenderSector, StaticSector, VertexLayout};
use xrf_renderer_core::{FrameEncoder, ProxyAllocator, UploadContext};
use xrf_testing::TestSkip;

use crate::context::gpu_requirements::can_trace;
use crate::feature::tracing::view_tlas::view_tlas_contents::ViewTlasContents;
use crate::feature::tracing::view_tlas::view_tlas_feature::ViewTlasFeature;
use crate::feature::view::view_feature::ViewFeature;
use crate::frame::frame_upload::FrameUpload;
use crate::scene::static_scene::item::sector::static_staged_sector::StaticStagedSector;
use crate::scene::static_scene::item::static_item_context::StaticItemContext;
use crate::scene::static_scene::static_scene::StaticScene;
use crate::scene::static_scene::trace::drawable_trace_instance::DrawableTraceInstance;
use crate::scene::static_scene::trace::static_trace::StaticTrace;
use crate::scene::static_scene::trace::static_trace_geometry::StaticTraceGeometry;
use crate::scene::static_scene::trace::static_trace_swaying::StaticTraceSwaying;
use crate::scene::texture::texture_cache::TextureCache;
use crate::tests::scene::static_scene::sector_fixture::create_sector_with_trees;
use crate::tests::support::test_context::create_test_context;
use crate::tests::support::test_sectors::add_sector;
use crate::tests::support::test_source::EmptySource;
use crate::tests::support::test_workers::create_workers;

fn create_tree(index: u32, x: f32) -> StaticTraceSwaying {
  StaticTraceSwaying {
    index,
    place: index,
    position: Vec3::new(x, 0.0, 0.0),
    transform: [0.0; 12],
    geometry: StaticTraceGeometry {
      layout: VertexLayout::Tree,
      first_index: 0,
      index_count: 3,
      vertex_start: 0,
      vertex_count: 3,
      surface: 0,
      is_cut_out: true,
      is_swaying: true,
      first_density: 0,
    },
  }
}

fn create_blas(device: &wgpu::Device) -> wgpu::Blas {
  device.create_blas(
    &wgpu::CreateBlasDescriptor {
      label: Some("view top level test"),
      flags: wgpu::AccelerationStructureFlags::PREFER_FAST_BUILD,
      update_mode: wgpu::AccelerationStructureUpdateMode::Build,
    },
    wgpu::BlasGeometrySizeDescriptors::Triangles {
      descriptors: vec![create_tree(0, 0.0).geometry.get_size()],
    },
  )
}

// Without wind the view uses the scene's shared structures.
#[test]
fn sways_the_near_trees_only_while_the_wind_blows() {
  let trees: [StaticTraceSwaying; 3] = [create_tree(0, 30.0), create_tree(1, 10.0), create_tree(2, 500.0)];
  let chosen = |amplitude: f32| -> Vec<u32> {
    ViewTlasFeature::choose(&trees, Vec3::ZERO, amplitude)
      .iter()
      .map(|tree| tree.index)
      .collect()
  };

  assert_eq!(chosen(0.2), vec![1, 0]);
  assert!(chosen(0.0).is_empty());
}

// A top level kept after the scene changed would trace geometry that left; one built every frame would slow a still
// view.
#[test]
fn builds_anew_only_for_what_moves_or_a_change_of_the_scenes_trace() {
  let Some(context) = create_test_context("to hold a view's top level") else {
    return;
  };

  if !can_trace(&context.device) {
    TestSkip::report(format_args!("'{}' has no ray queries", context.adapter_name));

    return;
  }

  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
  let scene: StaticScene = StaticScene::new(device);
  let mut trace: StaticTrace = StaticTrace::new(device, queue);
  let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));
  let mut view: ViewTlasFeature = ViewTlasFeature::default();
  let mut fill = |view: &mut ViewTlasFeature, trace: &StaticTrace, kinds: &[DrawableTraceInstance<'_>]| -> bool {
    view.fill(
      device,
      &mut encoder,
      &ViewTlasContents {
        trace,
        camera: Vec3::ZERO,
        sway_amplitude: 0.0,
        kinds,
      },
    );

    view.is_build_due()
  };

  assert!(fill(&mut view, &trace, &[]), "none built yet");
  view.abandon_frame();
  assert!(fill(&mut view, &trace, &[]), "the frame building it never submitted");
  view.end_frame();
  assert!(!fill(&mut view, &trace, &[]), "nothing changed since");

  let mut updating: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));

  trace.update(
    FrameUpload {
      device,
      queue,
      encoder: &mut updating,
    },
    &scene,
    |_| u64::MAX,
  );
  assert!(fill(&mut view, &trace, &[]), "the scene's instances listed anew");
  view.end_frame();

  let blas: wgpu::Blas = create_blas(device);
  let mover: [DrawableTraceInstance<'_>; 1] = [DrawableTraceInstance {
    blas: &blas,
    custom_index: 0,
    mask: StaticTrace::SOLID_MASK,
    transform: StaticTrace::IDENTITY,
  }];

  for frame in 0..2 {
    assert!(fill(&mut view, &trace, &mover), "a kind stands in it, frame {frame}");
    view.end_frame();
  }

  assert!(fill(&mut view, &trace, &[]), "the kind left");
  view.end_frame();
  assert!(!fill(&mut view, &trace, &[]), "still again");
}

// Only the instances that changed are filled again, so one left out would trace a tree bent by a wind long gone.
#[test]
fn holds_after_each_change_what_a_whole_fill_would() {
  let Some(context) = create_test_context("to hold a view's top level") else {
    return;
  };

  if !can_trace(&context.device) {
    TestSkip::report(format_args!("'{}' has no ray queries", context.adapter_name));

    return;
  }

  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
  let source: Arc<dyn RenderAssetSource> = Arc::new(EmptySource);
  let mut textures: TextureCache = TextureCache::new(device, queue, &create_workers());
  let mut scene: StaticScene = StaticScene::new(device);
  let mut sectors: ProxyAllocator<RenderSector> = ProxyAllocator::new();
  let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));
  let mut trace: StaticTrace = StaticTrace::new(device, queue);
  let places: [Vec3; 3] = [0.0, 100.0, 200.0].map(|x| Vec3::new(x, 0.0, 0.0));

  add_sector(
    &mut scene,
    &mut StaticItemContext {
      device,
      encoder: &mut encoder,
      textures: &mut textures,
      source: &source,
    },
    &[],
    sectors.allocate(),
    StaticStagedSector::stage(
      &UploadContext::new(device),
      StaticSector::from(create_sector_with_trees(0, &places)),
      &[],
    )
    .unwrap()
    .records,
  )
  .unwrap();
  scene.prepare_draws(device, &mut encoder);
  trace.update(
    FrameUpload {
      device,
      queue,
      encoder: &mut encoder,
    },
    &scene,
    |_| u64::MAX,
  );

  let trees: usize = trace.get_swaying().len();
  let listed: usize = trace.get_instance_count();

  assert_eq!((trees, listed), (3, 4), "the sector's own instance and its trees");

  let blas: wgpu::Blas = create_blas(device);
  let kind = |custom_index: u32| DrawableTraceInstance {
    blas: &blas,
    custom_index,
    mask: StaticTrace::SOLID_MASK,
    transform: StaticTrace::IDENTITY,
  };
  let mut view: ViewTlasFeature = ViewTlasFeature::default();

  for (step, camera, sway_amplitude, kinds) in [
    ("a tree sways", places[0], 0.2, vec![]),
    ("two kinds stand in", places[0], 0.2, vec![kind(10), kind(11)]),
    ("another tree sways", places[1], 0.2, vec![kind(12), kind(13)]),
    ("a kind left", places[1], 0.2, vec![kind(14)]),
    ("the wind fell", places[1], 0.0, vec![kind(15)]),
    ("it blows again, and the last kind left", places[2], 0.2, vec![]),
  ] {
    view.fill(
      device,
      &mut encoder,
      &ViewTlasContents {
        trace: &trace,
        camera,
        sway_amplitude,
        kinds: &kinds,
      },
    );
    view.end_frame();

    let held: &[Option<wgpu::TlasInstance>] = view.get_tlas().unwrap().get();
    let mut whole: wgpu::Tlas = device.create_tlas(&wgpu::CreateTlasDescriptor {
      label: Some("view top level test"),
      max_instances: held.len() as u32,
      flags: wgpu::AccelerationStructureFlags::PREFER_FAST_BUILD,
      update_mode: wgpu::AccelerationStructureUpdateMode::Build,
    });

    trace.fill_tlas(&mut whole, &view.map_swayed());

    assert_eq!(view.map_swayed().len(), usize::from(sway_amplitude > 0.0), "{step}");
    assert_eq!(
      format!("{:?}", &held[..listed]),
      format!("{:?}", &whole.get()[..listed]),
      "{step}"
    );
    assert_eq!(
      held[listed..]
        .iter()
        .flatten()
        .map(|it| it.custom_data)
        .collect::<Vec<u32>>(),
      kinds.iter().map(|it| it.custom_index).collect::<Vec<u32>>(),
      "{step}"
    );
  }
}
