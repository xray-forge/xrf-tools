use xrf_math::glam::Vec3;
use xrf_renderer_contract::StaticLayout;
use xrf_testing::TestSkip;

use crate::context::gpu_requirements::can_trace;
use crate::feature::scene::drawable::drawable_trace_instance::DrawableTraceInstance;
use crate::feature::tracing::view_tlas::view_tlas_contents::ViewTlasContents;
use crate::feature::tracing::view_tlas::view_tlas_feature::ViewTlasFeature;
use crate::feature::view::view_feature::ViewFeature;
use crate::frame::frame_encoder::FrameEncoder;
use crate::frame::frame_upload::FrameUpload;
use crate::scene::static_scene::static_scene::StaticScene;
use crate::scene::static_scene::trace::static_trace::StaticTrace;
use crate::scene::static_scene::trace::static_trace_geometry::StaticTraceGeometry;
use crate::scene::static_scene::trace::static_trace_swaying::StaticTraceSwaying;
use crate::tests::support::test_context::create_test_context;

fn create_tree(index: u32, x: f32) -> StaticTraceSwaying {
  StaticTraceSwaying {
    index,
    place: index,
    position: Vec3::new(x, 0.0, 0.0),
    transform: [0.0; 12],
    geometry: StaticTraceGeometry {
      layout: StaticLayout::Tree,
      first_index: 0,
      index_count: 3,
      vertex_start: 0,
      vertex_count: 3,
      surface: 0,
      is_cut_out: true,
      is_foliage: true,
      first_density: 0,
    },
  }
}

// Without wind the view keeps the scene's shared structures.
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

// One left standing after the scene changed would trace geometry that left; one built each frame for nothing holds up
// every frame of a still view.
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
  let scene: StaticScene = StaticScene::new(device, queue);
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

  let blas: wgpu::Blas = device.create_blas(
    &wgpu::CreateBlasDescriptor {
      label: Some("view top level test"),
      flags: wgpu::AccelerationStructureFlags::PREFER_FAST_BUILD,
      update_mode: wgpu::AccelerationStructureUpdateMode::Build,
    },
    wgpu::BlasGeometrySizeDescriptors::Triangles {
      descriptors: vec![create_tree(0, 0.0).geometry.get_size()],
    },
  );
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
