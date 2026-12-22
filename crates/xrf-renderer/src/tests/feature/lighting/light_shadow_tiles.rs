use std::cmp::Ordering;
use std::sync::Arc;

use xrf_collections::{HashMap, HashSet};
use xrf_engine_target::XrayEngine;
use xrf_math::glam::{Vec3, Vec4};
use xrf_math::{Vector3d, glam};
use xrf_renderer_contract::{CameraView, RenderAssetSource, RenderLightsSettings, RenderShadowSettings};
use xrf_renderer_core::{ProxyAllocator, ProxyHandle};
use xrf_visual::{LightDescription, LightKind, LightSource, LightsDescription};

use crate::feature::lighting::lights::asks::light_asks::LightAsks;
use crate::feature::lighting::lights::asks::light_gates::LightGates;
use crate::feature::lighting::lights::asks::lights_frame::LightsFrame;
use crate::feature::lighting::shadows::atlas::level_light_shadows::LevelLightShadows;
use crate::feature::lighting::shadows::atlas::light_face_rank::LightFaceRank;
use crate::feature::lighting::shadows::atlas::light_shadow_ask::LightShadowAsk;
use crate::feature::lighting::shadows::shadow_frame::ShadowFrame;
use crate::feature::lighting::shadows::shadow_sway::ShadowSway;
use crate::feature::scene::drawable::casters::light_casters::LightCasters;
use crate::feature::scene::grass::cards::grass_shadow_casters::GrassShadowCasters;
use crate::feature::scene::statics::cull::shadow_culls::ShadowCulls;
use crate::frame::frame_encoder::FrameEncoder;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::lighting::lamp::light_basis::LightBasis;
use crate::pass::view::view_binding::ViewBinding;
use crate::scene::level::lights::level_lights::LevelLights;
use crate::scene::static_scene::static_scene::StaticScene;
use crate::scene::texture::texture_cache::TextureCache;
use crate::tests::support::test_context::create_test_context;
use crate::tests::support::test_random::TestRandom;
use crate::tests::support::test_source::EmptySource;
use crate::tests::support::test_time::at;
use crate::tests::support::test_workers::create_workers;

// Near the eye, wide and long enough to want the largest square.
fn light(kind: LightKind, x: f32) -> LightDescription {
  LightDescription {
    kind,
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

// Fifteen spots take fifteen of the atlas's sixteen largest squares, leaving the point light a quarter size until
// the spots leave view.
#[test]
fn grows_a_light_given_smaller_squares_back_once_room_is_made() {
  let Some(context) = create_test_context("to hold the lights' shadow atlas") else {
    return;
  };
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
  let mut shadows: LevelLightShadows = LevelLightShadows::new(device, &ViewBinding::create_layout(device));
  let statics: StaticScene = StaticScene::new(device, queue);
  let sway: ShadowSway<'_> = ShadowSway {
    amplitude: 0.0,
    reach: 0.0,
    time: at(1.0),
    places: &[],
  };
  let mut handles: ProxyAllocator<LightDescription> = ProxyAllocator::new();
  let spots: Vec<(ProxyHandle<LightDescription>, LightDescription)> = (0..15)
    .map(|index| (handles.allocate(), light(LightKind::Spot, index as f32 * 0.1)))
    .collect();
  let point: (ProxyHandle<LightDescription>, LightDescription) = (handles.allocate(), light(LightKind::Point, 0.0));
  let ask = |shadows: &mut LevelLightShadows, (handle, light): &(ProxyHandle<LightDescription>, LightDescription)| {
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
  };
  let square = |side: u64| side * side;

  shadows.begin();
  spots.iter().for_each(|spot| ask(&mut shadows, spot));
  ask(&mut shadows, &point);

  assert_eq!(
    u64::from(shadows.get_atlas_use().used),
    15 * square(1024) + 6 * square(256),
    "the point light's faces at a quarter of its size, every other light in view"
  );

  shadows.begin();
  ask(&mut shadows, &point);

  // The smaller squares still held the one square left while the six were found, so six spots gave theirs.
  assert_eq!(
    u64::from(shadows.get_atlas_use().used),
    (9 + 6) * square(1024),
    "nine spots and its six faces at its own size, its smaller squares given back"
  );
}

// More lights than the atlas holds come into view and leave it, kept ready out of it, drawn, shrunk, grown and
// evicted, with frames abandoned and the lights forgotten between: `begin` asserts every frame that the squares in use
// are the lights' faces, and once the lights are forgotten the atlas is whole again.
#[test]
fn gives_back_every_square_through_frames_of_lights_coming_and_going() {
  let Some(context) = create_test_context("to hold the lights' shadow atlas") else {
    return;
  };
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
  let mut shadows: LevelLightShadows = LevelLightShadows::new(device, &ViewBinding::create_layout(device));
  let statics: StaticScene = StaticScene::new(device, queue);
  // The recording view's shadow culls, which each granted face takes a slot of.
  let mut culls: ShadowCulls = ShadowCulls::new(device);
  let settings: RenderShadowSettings = RenderShadowSettings::default();
  let camera: CameraView = CameraView::new(
    Vec3::ZERO,
    glam::camera::rh::view::look_at_mat4(Vec3::ZERO, Vec3::Z, Vec3::Y),
    60.0,
    1.0,
    0.1,
    1000.0,
  );
  let mut handles: ProxyAllocator<LightDescription> = ProxyAllocator::new();
  // Nearest first, as a view asks for them; the points six faces each, so a few fill the atlas.
  let lights: Vec<(ProxyHandle<LightDescription>, LightDescription)> = (0..24)
    .map(|index| {
      let kind: LightKind = if index % 2 == 0 {
        LightKind::Spot
      } else {
        LightKind::Point
      };

      (handles.allocate(), light(kind, index as f32 * 1.5))
    })
    .collect();
  let mut random: TestRandom = TestRandom::new(0x9e37_79b9_7f4a_7c15);

  for frame in 1..=120 {
    let in_view: Vec<bool> = lights.iter().map(|_| random.next(3) == 0).collect();
    let sway: ShadowSway<'_> = ShadowSway {
      amplitude: 0.0,
      reach: 0.0,
      time: at(f64::from(frame) / 30.0),
      places: &[],
    };
    let mut scheduler: TimeSliceScheduler = TimeSliceScheduler::new();
    let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));

    shadows.begin();
    shadows.cast(&sway, &[]);
    lights
      .iter()
      .zip(&in_view)
      .filter(|(_, is_in_view)| **is_in_view)
      .for_each(|((handle, _), _)| shadows.see(*handle));

    // Every light in view first, then a few kept ready out of it.
    for is_in_view in [true, false] {
      for ((handle, light), _) in lights.iter().zip(&in_view).filter(|(_, seen)| **seen == is_in_view) {
        if !is_in_view && random.next(4) > 0 {
          continue;
        }

        let basis: LightBasis = LightBasis::of(light);

        shadows.ask(&LightShadowAsk {
          handle: *handle,
          light,
          basis: &basis,
          eye: Vec3::ZERO,
          forward: Vec3::Z,
          is_in_view,
          is_driving: true,
          is_cut: false,
          statics: &statics,
          sway: &sway,
          casters: &[],
        });
      }
    }

    scheduler.begin(1000.0, &[], &[]);
    shadows.offer(&mut scheduler);
    scheduler.grant();
    culls.begin(statics.cull.get_list_bytes());
    shadows.prepare(
      device,
      &mut encoder,
      &ShadowFrame {
        scene: &statics,
        camera: &camera,
        settings: &settings,
        sun_direction: Vec3::NEG_Y,
        foliage_strength: 1.0,
        is_sunlit: true,
        switches: Vec4::ONE,
        sway,
        casters: &[],
      },
      (&scheduler, &mut culls),
    );

    if random.next(4) == 0 {
      shadows.abandon_frame();
    }

    if frame % 50 == 0 {
      shadows.forget_lights();
    }
  }

  shadows.begin();
  shadows.forget_lights();

  assert_eq!(shadows.get_atlas_use().used, 0, "every square given back");
}

// Until every face of a light holds what the grass casts into it, some hold another light's; and once the grass is gone
// its shadow goes with it, at once.
#[test]
fn a_light_takes_its_translucent_casters_once_every_face_holds_them() {
  let Some(context) = create_test_context("to hold the lights' shadow atlas") else {
    return;
  };
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
  let mut shadows: LevelLightShadows = LevelLightShadows::new(device, &ViewBinding::create_layout(device));
  let statics: StaticScene = StaticScene::new(device, queue);
  let mut culls: ShadowCulls = ShadowCulls::new(device);
  let settings: RenderShadowSettings = RenderShadowSettings::default();
  let camera: CameraView = CameraView::new(Vec3::ZERO, glam::Mat4::IDENTITY, 60.0, 1.0, 0.1, 1000.0);
  let handle: ProxyHandle<LightDescription> = ProxyAllocator::new().allocate();
  let lamp: LightDescription = light(LightKind::Point, 0.0);
  let grass: [LightCasters; 1] = [GrassShadowCasters::get_light_casters(50.0, 0.7)];
  let mut frame = |casters: &[LightCasters], is_granted: bool| {
    let sway: ShadowSway<'_> = ShadowSway {
      amplitude: 0.0,
      reach: 0.0,
      time: at(1.0),
      places: &[],
    };
    let mut scheduler: TimeSliceScheduler = TimeSliceScheduler::new();
    let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));

    shadows.begin();
    shadows.cast(&sway, casters);
    shadows.see(handle);
    shadows.ask(&LightShadowAsk {
      handle,
      light: &lamp,
      basis: &LightBasis::of(&lamp),
      eye: Vec3::ZERO,
      forward: Vec3::Z,
      is_in_view: true,
      is_driving: true,
      is_cut: false,
      statics: &statics,
      sway: &sway,
      casters,
    });
    scheduler.begin(1000.0, &[], &[]);

    if is_granted {
      shadows.offer(&mut scheduler);
    }

    scheduler.grant();
    culls.begin(statics.cull.get_list_bytes());
    shadows.prepare(
      device,
      &mut encoder,
      &ShadowFrame {
        scene: &statics,
        camera: &camera,
        settings: &settings,
        sun_direction: Vec3::NEG_Y,
        foliage_strength: 1.0,
        is_sunlit: true,
        switches: Vec4::ONE,
        sway,
        casters: &[],
      },
      (&scheduler, &mut culls),
    );

    (
      shadows.get_set(handle).is_some(),
      shadows.get_translucent_strength(handle),
    )
  };

  for _ in 0..4 {
    frame(&[], true);
  }

  assert_eq!(frame(&[], true), (true, 0.0), "lit, with no grass about it");
  assert_eq!(frame(&grass, false), (true, 0.0), "its faces yet to draw the grass");

  for _ in 0..4 {
    frame(&grass, true);
  }

  assert_eq!(frame(&grass, true), (true, 0.7));
  assert_eq!(frame(&[], false), (true, 0.0), "the grass gone, its faces yet to draw");
  assert_eq!(
    shadows.get_atlas().translucents.texture().width(),
    LevelLightShadows::ATLAS_SIZE,
    "held for the grass to come back"
  );
}

// The level's lights read again take the handles of those before, whose faces stand elsewhere.
#[test]
fn lets_every_face_go_once_the_levels_lights_are_read_again() {
  let Some(context) = create_test_context("to hold the lights' shadow atlas") else {
    return;
  };
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
  let source: Arc<dyn RenderAssetSource> = Arc::new(EmptySource);
  let mut textures: TextureCache = TextureCache::new(device, queue, &create_workers());
  let mut shadows: LevelLightShadows = LevelLightShadows::new(device, &ViewBinding::create_layout(device));
  let mut lights: LevelLights = LevelLights::new();
  let statics: StaticScene = StaticScene::new(device, queue);
  let mut read = |lights: &mut LevelLights| {
    lights.add_lights(
      LightsDescription {
        lights: vec![light(LightKind::Spot, 0.0)],
        ..LightsDescription::default()
      },
      &mut textures,
      &source,
    );
  };

  read(&mut lights);

  let asks: LightAsks = LightAsks::pick(
    &lights,
    LightsFrame {
      camera: CameraView::new(
        Vec3::ZERO,
        glam::camera::rh::view::look_at_mat4(Vec3::ZERO, Vec3::Z, Vec3::Y),
        60.0,
        1.0,
        0.1,
        1000.0,
      ),
      settings: RenderLightsSettings::default(),
      engine: XrayEngine::Vanilla,
      lod: (0.0, 0.0),
      sway_amplitude: 0.0,
      casters: None,
      is_linear: false,
      is_specular_linear: false,
      anchor: None,
      is_falloff_inverse_square: false,
      light_scale: 1.0,
      is_cut: false,
      time: at(1.0),
    },
    LightGates {
      campfire_shares: &HashMap::new(),
      slow_zones: &HashSet::new(),
      is_detector_hidden_lit: true,
    },
  );

  shadows.begin();
  shadows.settle(&[&asks], &lights, &statics);
  assert!(
    shadows.get_atlas_use().used > 0,
    "the light in view takes a square of the atlas"
  );

  shadows.begin();
  shadows.settle(&[], &lights, &statics);
  assert!(
    shadows.get_atlas_use().used > 0,
    "and keeps it through a frame nothing asks in"
  );

  read(&mut lights);
  shadows.begin();
  shadows.settle(&[], &lights, &statics);
  assert_eq!(shadows.get_atlas_use().used, 0, "which the lights read again let go");
}

// A year in, `f32` seconds step by two and the two draws would tie.
#[test]
fn takes_the_face_drawn_longest_ago_first_a_year_into_the_level() {
  let year: f64 = 365.0 * 24.0 * 3600.0;
  let (earlier, later) = (
    LightFaceRank::DrawnAt(at(year + 0.1)),
    LightFaceRank::DrawnAt(at(year + 0.2)),
  );

  assert_eq!(earlier.compare(later), Ordering::Less);
  assert_eq!(later.compare(earlier), Ordering::Greater);
  assert_eq!(
    LightFaceRank::Distance(1.0).compare(LightFaceRank::Distance(2.0)),
    Ordering::Less,
    "a stale face by its light's distance, nearest first"
  );
}

// On a frame with no time to spare a light in view holding no faces yet, unlit, has them drawn that frame and is lit,
// whether or not the camera just cut away.
#[test]
fn draws_an_unlit_lights_faces_in_view_at_once() {
  let Some(context) = create_test_context("to hold the lights' shadow atlas") else {
    return;
  };
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
  let statics: StaticScene = StaticScene::new(device, queue);
  let mut culls: ShadowCulls = ShadowCulls::new(device);
  let settings: RenderShadowSettings = RenderShadowSettings::default();
  let camera: CameraView = CameraView::new(
    Vec3::ZERO,
    glam::camera::rh::view::look_at_mat4(Vec3::ZERO, Vec3::Z, Vec3::Y),
    60.0,
    1.0,
    0.1,
    1000.0,
  );
  let sway: ShadowSway<'_> = ShadowSway {
    amplitude: 0.0,
    reach: 0.0,
    time: at(1.0),
    places: &[],
  };
  let mut handles: ProxyAllocator<LightDescription> = ProxyAllocator::new();
  let spot: (ProxyHandle<LightDescription>, LightDescription) = (handles.allocate(), light(LightKind::Spot, 0.0));

  for is_cut in [false, true] {
    let mut shadows: LevelLightShadows = LevelLightShadows::new(device, &ViewBinding::create_layout(device));
    let mut scheduler: TimeSliceScheduler = TimeSliceScheduler::new();
    let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));
    let basis: LightBasis = LightBasis::of(&spot.1);

    shadows.begin();
    shadows.cast(&sway, &[]);
    shadows.see(spot.0);
    shadows.ask(&LightShadowAsk {
      handle: spot.0,
      light: &spot.1,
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
    scheduler.begin(0.0, &[], &[]);
    shadows.offer(&mut scheduler);
    scheduler.grant();
    culls.begin(statics.cull.get_list_bytes());
    shadows.prepare(
      device,
      &mut encoder,
      &ShadowFrame {
        scene: &statics,
        camera: &camera,
        settings: &settings,
        sun_direction: Vec3::NEG_Y,
        foliage_strength: 1.0,
        is_sunlit: true,
        switches: Vec4::ONE,
        sway,
        casters: &[],
      },
      (&scheduler, &mut culls),
    );

    // A light shows its faces once every one is drawn.
    assert!(
      shadows.get_set(spot.0).is_some(),
      "lit by its shadow this frame, cut {is_cut}"
    );
  }
}

// Else the first lamp the eye brings into reach of grass or of a tree has an atlas made, which holds up its frame.
#[test]
fn holds_the_atlases_its_scene_may_need_before_any_light_asks() {
  let Some(context) = create_test_context("to hold the lights' shadow atlas") else {
    return;
  };
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
  let mut shadows: LevelLightShadows = LevelLightShadows::new(device, &ViewBinding::create_layout(device));
  let statics: StaticScene = StaticScene::new(device, queue);
  let mut culls: ShadowCulls = ShadowCulls::new(device);
  let settings: RenderShadowSettings = RenderShadowSettings::default();
  let camera: CameraView = CameraView::new(Vec3::ZERO, glam::Mat4::IDENTITY, 60.0, 1.0, 0.1, 1000.0);
  let grass: [LightCasters; 1] = [GrassShadowCasters::get_light_casters(50.0, 0.7)];
  let mut hold = |casters: &[LightCasters]| -> u32 {
    let sway: ShadowSway<'_> = ShadowSway {
      amplitude: 1.0,
      reach: 0.0,
      time: at(1.0),
      places: &[],
    };
    let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));

    shadows.begin();
    shadows.cast(&sway, casters);
    culls.begin(statics.cull.get_list_bytes());
    shadows.prepare(
      device,
      &mut encoder,
      &ShadowFrame {
        scene: &statics,
        camera: &camera,
        settings: &settings,
        sun_direction: Vec3::NEG_Y,
        foliage_strength: 1.0,
        is_sunlit: true,
        switches: Vec4::ONE,
        sway,
        casters: &[],
      },
      (&TimeSliceScheduler::new(), &mut culls),
    );

    shadows.get_atlas().translucents.texture().width()
  };

  assert_eq!(hold(&[]), 1, "none for a scene with nothing translucent to cast");
  assert_eq!(hold(&grass), LevelLightShadows::ATLAS_SIZE);
}
