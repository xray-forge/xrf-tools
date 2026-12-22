use xrf_math::glam::{Vec3, Vec4};
use xrf_math::{Vector3d, glam};
use xrf_renderer_contract::{CameraView, RenderReflectionProbeResolution, RenderShadowSettings};
use xrf_renderer_core::{ProxyAllocator, ProxyHandle};
use xrf_visual::{LightDescription, LightKind, LightSource};

use crate::feature::lighting::shadows::atlas::level_light_shadows::LevelLightShadows;
use crate::feature::lighting::shadows::atlas::light_shadow_ask::LightShadowAsk;
use crate::feature::lighting::shadows::shadow_frame::ShadowFrame;
use crate::feature::lighting::shadows::shadow_sway::ShadowSway;
use crate::feature::lighting::shadows::top_down::top_down_map::TopDownMap;
use crate::feature::lighting::shadows::top_down::top_down_shape::TopDownShape;
use crate::feature::scene::statics::cull::shadow_culls::ShadowCulls;
use crate::feature::tracing::reflection_probe::reflection_probe_cube::ReflectionProbeCube;
use crate::feature::view::view_feature::ViewFeature;
use crate::feature::view::view_restart::ViewRestart;
use crate::frame::frame_encoder::FrameEncoder;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::lighting::lamp::light_basis::LightBasis;
use crate::pass::view::view_binding::ViewBinding;
use crate::scene::static_scene::static_scene::StaticScene;
use crate::tests::support::test_context::create_test_context;
use crate::tests::support::test_time::at;

/// A shadowed point light `x` metres along the eye's right, two ahead.
fn point(x: f32) -> LightDescription {
  LightDescription {
    kind: LightKind::Point,
    position: Vector3d::new(x, 0.0, 2.0),
    direction: Vector3d::new(0.0, 0.0, -1.0),
    right: Vector3d::new(1.0, 0.0, 0.0),
    color: [1.0, 1.0, 1.0],
    range: 16.0,
    range_jitter: 0.0,
    cone: std::f32::consts::FRAC_PI_2,
    near: 0.0,
    projector: None,
    animator: None,
    animator_scale: 0.0,
    is_shadowed: true,
    source: LightSource::Lamp,
    volumetric: None,
  }
}

/// A camera at `position` looking along the depth axis.
fn camera(position: Vec3) -> CameraView {
  CameraView::new(
    position,
    glam::camera::rh::view::look_at_mat4(position, position + Vec3::Z, Vec3::Y),
    60.0,
    1.0,
    0.1,
    1000.0,
  )
}

// The frame's slots are claimed one by one or several together until none is left; a claim past them is refused, which
// leaves the frame owing work, and the next frame has them all again.
#[test]
fn refuses_a_claim_past_the_frames_slots() {
  let Some(context) = create_test_context("to hold the shadow culls") else {
    return;
  };
  let mut culls: ShadowCulls = ShadowCulls::new(&context.device);
  let most: u32 = ShadowCulls::MOST_SLOTS as u32;

  culls.begin(64);

  assert_eq!(culls.claim_slot(), Some(0));
  assert_eq!(culls.claim_slots(most - 3), Some(1..most - 2));
  assert!(culls.is_whole());
  assert_eq!(culls.claim_slots(3), None, "too few left for three together");
  assert!(!culls.is_whole(), "a frame owing work");
  assert_eq!(culls.claim_slots(2), Some(most - 2..most));
  assert_eq!(culls.claim_slot(), None);

  culls.begin(64);

  assert!(culls.is_whole());
  assert_eq!(culls.claim_slot(), Some(0));
}

// A top-down map granted on a frame whose slots are spent draws nothing then, and draws at once the next, owed, on a
// frame with no time to spare.
#[test]
fn draws_a_map_the_full_frame_refused_at_once_the_next() {
  let Some(context) = create_test_context("to hold a top-down map") else {
    return;
  };
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
  let statics: StaticScene = StaticScene::new(device, queue);
  let settings: RenderShadowSettings = RenderShadowSettings::default();
  let mut culls: ShadowCulls = ShadowCulls::new(device);
  let shape: TopDownShape = TopDownShape::RAIN_SHADOW_MAP;
  let mut map: TopDownMap = TopDownMap::new(device, &ViewBinding::create_layout(device), shape);
  let mut frame = |map: &mut TopDownMap, x: f32, budget: f32, is_full: bool| -> bool {
    let camera: CameraView = camera(Vec3::new(x, 0.0, 0.0));
    let shadow: ShadowFrame<'_> = ShadowFrame {
      scene: &statics,
      camera: &camera,
      settings: &settings,
      sun_direction: Vec3::NEG_Y,
      foliage_strength: 1.0,
      is_sunlit: true,
      switches: Vec4::ONE,
      sway: ShadowSway {
        amplitude: 0.0,
        reach: 0.0,
        time: at(0.0),
        places: &[],
      },
      casters: &[],
    };
    let mut scheduler: TimeSliceScheduler = TimeSliceScheduler::new();
    let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));

    scheduler.begin(budget, &[], &[]);
    map.offer(&shadow, &mut scheduler);
    scheduler.grant();
    culls.begin(statics.cull.get_list_bytes());

    if is_full {
      culls.claim_slots(ShadowCulls::MOST_SLOTS as u32);
    }

    map.commit(&mut encoder, &shadow, (&scheduler, &mut culls));

    map.is_due()
  };
  let far: f32 = shape.width * 3.0;

  assert!(frame(&mut map, 0.0, 0.0, false));
  assert!(!frame(&mut map, far, 1000.0, true), "granted, but no slot left");
  assert!(frame(&mut map, far, 0.0, false), "owed, at once");
}

// A cut frame with every cache due: the movable rows and the cascades claim their few first (here as plain claims),
// then the probe its six faces, the three top-down maps a region each, and last the faces of ten point lights in view,
// sixty, far past the frame's slots. Nothing panics; the probe draws all six faces that frame; the faces take the slots
// left and the rest draw the next frame, owed at once though it has no time to spare.
#[test]
fn draws_a_cut_frame_within_the_slots_its_faces_last() {
  let Some(context) = create_test_context("to hold a cut frame's caches") else {
    return;
  };
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
  let layout: wgpu::BindGroupLayout = ViewBinding::create_layout(device);
  let statics: StaticScene = StaticScene::new(device, queue);
  let settings: RenderShadowSettings = RenderShadowSettings::default();
  let mut culls: ShadowCulls = ShadowCulls::new(device);
  let probe: RenderReflectionProbeResolution = RenderReflectionProbeResolution::R256;
  let mut cube: ReflectionProbeCube = ReflectionProbeCube::new(device, &layout);
  let mut maps: Vec<TopDownMap> = [
    TopDownShape::RAIN_SHADOW_MAP,
    TopDownShape::LEVEL_SURFACE,
    TopDownShape::LEVEL_WATER,
  ]
  .into_iter()
  .map(|shape| TopDownMap::new(device, &layout, shape))
  .collect();
  let mut shadows: LevelLightShadows = LevelLightShadows::new(device, &layout);
  let mut handles: ProxyAllocator<LightDescription> = ProxyAllocator::new();
  let lights: Vec<(ProxyHandle<LightDescription>, LightDescription)> = (0..10)
    .map(|index| (handles.allocate(), point(index as f32 * 1.5)))
    .collect();
  let sway: ShadowSway<'_> = ShadowSway {
    amplitude: 0.0,
    reach: 0.0,
    time: at(1.0),
    places: &[],
  };
  let there: Vec3 = Vec3::new(4000.0, 0.0, 0.0);
  // A frame at `position`, the lights asked for by a view that cut away where `is_cut`: answers the slots claimed and
  // the lights lit by their faces.
  let mut frame =
    |position: Vec3,
     is_cut: bool,
     (cube, maps, shadows): (&mut ReflectionProbeCube, &mut [TopDownMap], &mut LevelLightShadows)| {
      let camera: CameraView = camera(position);
      let shadow: ShadowFrame<'_> = ShadowFrame {
        scene: &statics,
        camera: &camera,
        settings: &settings,
        sun_direction: Vec3::NEG_Y,
        foliage_strength: 1.0,
        is_sunlit: true,
        switches: Vec4::ONE,
        sway,
        casters: &[],
      };
      let mut scheduler: TimeSliceScheduler = TimeSliceScheduler::new();
      let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));

      if is_cut {
        cube.restart(ViewRestart::Cut);
        maps.iter_mut().for_each(TopDownMap::cut);
      }

      scheduler.begin(0.0, &[], &[]);
      cube.offer(device, &shadow, probe, &mut scheduler);
      maps.iter_mut().for_each(|map| map.offer(&shadow, &mut scheduler));
      shadows.begin();
      shadows.cast(&sway, &[]);

      for (handle, light) in &lights {
        let basis: LightBasis = LightBasis::of(light);

        shadows.see(*handle);
        shadows.ask(&LightShadowAsk {
          handle: *handle,
          light,
          basis: &basis,
          eye: Vec3::ZERO,
          forward: Vec3::Z,
          is_in_view: true,
          is_driving: true,
          is_cut,
          statics: &statics,
          sway: &sway,
          casters: &[],
        });
      }

      shadows.offer(&mut scheduler);
      scheduler.grant();
      culls.begin(statics.cull.get_list_bytes());

      for _ in 0..4 + 6 {
        culls.claim_slot();
      }

      cube.commit(&mut encoder, &shadow, probe, (&scheduler, &mut culls));
      maps
        .iter_mut()
        .for_each(|map| map.commit(&mut encoder, &shadow, (&scheduler, &mut culls)));
      shadows.prepare(device, &mut encoder, &shadow, (&scheduler, &mut culls));

      let lit: usize = lights
        .iter()
        .filter(|(handle, _)| shadows.get_set(*handle).is_some())
        .count();

      (culls.get_count() + 4 + 6, lit)
    };

  frame(Vec3::ZERO, false, (&mut cube, &mut maps, &mut shadows));

  let (claimed, lit): (u32, usize) = frame(there, true, (&mut cube, &mut maps, &mut shadows));

  assert_eq!(claimed, ShadowCulls::MOST_SLOTS as u32, "every slot, none past");
  assert!(
    cube.list_drawn_from().iter().all(|position| *position == Some(there)),
    "the probe's six faces from where the camera cut to, that frame"
  );
  assert!(maps.iter().all(TopDownMap::is_due), "every map that frame");

  let (_, later): (u32, usize) = frame(there, false, (&mut cube, &mut maps, &mut shadows));

  assert!(
    later > lit,
    "the faces the cut frame had no room for draw the next, owed: {lit} then {later} lit"
  );
}

// Ten point lights come into view with no cut and no time to spare, as a level shown anew or one walked into: their
// sixty faces, all holding nothing, draw at once as far as the frame's slots go, and the frame is not whole while the
// rest wait; the next draws them and is whole, every light lit, where the time slice alone lit a face a frame.
#[test]
fn lights_unlit_lights_in_view_at_once_without_a_cut() {
  let Some(context) = create_test_context("to hold the lights' faces") else {
    return;
  };
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
  let layout: wgpu::BindGroupLayout = ViewBinding::create_layout(device);
  let statics: StaticScene = StaticScene::new(device, queue);
  let settings: RenderShadowSettings = RenderShadowSettings::default();
  let mut culls: ShadowCulls = ShadowCulls::new(device);
  let mut shadows: LevelLightShadows = LevelLightShadows::new(device, &layout);
  let mut handles: ProxyAllocator<LightDescription> = ProxyAllocator::new();
  let lights: Vec<(ProxyHandle<LightDescription>, LightDescription)> = (0..10)
    .map(|index| (handles.allocate(), point(index as f32 * 1.5)))
    .collect();
  let sway: ShadowSway<'_> = ShadowSway {
    amplitude: 0.0,
    reach: 0.0,
    time: at(1.0),
    places: &[],
  };
  let camera: CameraView = camera(Vec3::ZERO);
  // A frame with no time to spare: answers the lights lit by their faces and whether the frame drew all it owed.
  let mut frame = |shadows: &mut LevelLightShadows| -> (usize, bool) {
    let shadow: ShadowFrame<'_> = ShadowFrame {
      scene: &statics,
      camera: &camera,
      settings: &settings,
      sun_direction: Vec3::NEG_Y,
      foliage_strength: 1.0,
      is_sunlit: true,
      switches: Vec4::ONE,
      sway,
      casters: &[],
    };
    let mut scheduler: TimeSliceScheduler = TimeSliceScheduler::new();
    let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));

    scheduler.begin(0.0, &[], &[]);
    shadows.begin();
    shadows.cast(&sway, &[]);

    // Every light in view is seen before any asks, as the scene settles them, so none makes room from another.
    lights.iter().for_each(|(handle, _)| shadows.see(*handle));

    for (handle, light) in &lights {
      let basis: LightBasis = LightBasis::of(light);

      shadows.ask(&LightShadowAsk {
        handle: *handle,
        light,
        basis: &basis,
        eye: Vec3::ZERO,
        forward: Vec3::Z,
        is_in_view: true,
        is_driving: true,
        is_cut: false,
        statics: &statics,
        sway: &sway,
        casters: &[],
      });
    }

    shadows.offer(&mut scheduler);
    scheduler.grant();
    culls.begin(statics.cull.get_list_bytes());
    shadows.prepare(device, &mut encoder, &shadow, (&scheduler, &mut culls));

    let lit: usize = lights
      .iter()
      .filter(|(handle, _)| shadows.get_set(*handle).is_some())
      .count();

    (lit, culls.is_whole())
  };

  let (first, is_first_whole): (usize, bool) = frame(&mut shadows);

  assert_eq!(
    first,
    ShadowCulls::MOST_SLOTS / 6,
    "every slot's faces drawn, a light lit for each six"
  );
  assert!(!is_first_whole, "owing the faces past its slots");

  let (second, is_second_whole): (usize, bool) = frame(&mut shadows);

  assert_eq!(second, lights.len(), "the rest drawn the next frame");
  assert!(is_second_whole);
}
