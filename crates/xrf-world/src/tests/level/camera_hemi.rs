//! The camera's hemi comes with the level, not with its particles.

use std::sync::Arc;
use std::time::{Duration, Instant};

use xray_level::LevelLight;
use xrf_collections::HashMap;
use xrf_geometry::BvhTracer;
use xrf_math::Vector3d;
use xrf_math::glam::Vec3;
use xrf_renderer_contract::{RenderSceneFrame, RenderSceneId, RenderViewportId, RenderWorld};
use xrf_visual::HemiEstimator;

use crate::host::world_scene_source::WorldSceneSource;
use crate::level::effects::camera_hemi::CameraHemi;
use crate::tests::fixtures::{SilentSink, TestLevelSource};
use crate::tests::test_workers::create_workers;
use crate::world::World;

const WAIT: Duration = Duration::from_secs(10);

/// `hemi_value` under open sky: all 26 samples open, times 0.08.
const OPEN_SKY: f32 = 0.08;

const QUIET: Duration = Duration::from_millis(300);

fn advance_until(source: TestLevelSource, wait: Duration, until: impl Fn(Option<f32>) -> bool) -> Option<f32> {
  let mut world: World = World::new(create_workers());
  let viewport: RenderViewportId = RenderViewportId(1);

  world.attach(viewport, Box::new(SilentSink));
  world
    .show_level(viewport, Some(Arc::new(source)))
    .expect("the level shown");

  let started: Instant = Instant::now();
  let mut hemi: Option<f32> = None;

  while started.elapsed() < wait {
    let frames: HashMap<RenderSceneId, RenderSceneFrame> = world.advance_scenes(Instant::now(), HashMap::new());

    hemi = frames.values().find_map(|frame| frame.camera_sky_visibility);

    if until(hemi) {
      break;
    }

    std::thread::sleep(Duration::from_millis(2));
  }

  hemi
}

// The test level reads no particles, as when `particles.xr` is unreadable; the camera's hemi must still be known.
#[test]
fn estimates_the_camera_hemi_of_a_level_whose_particles_do_not_read() {
  let open: BvhTracer = BvhTracer::new(&[], &[]);
  let hemi: Option<f32> = advance_until(
    TestLevelSource {
      hemi: Some(Arc::new(HemiEstimator::new(Arc::new(open), &[]))),
      ..TestLevelSource::default()
    },
    WAIT,
    |hemi| hemi.is_some_and(|hemi| (hemi - OPEN_SKY).abs() < 1e-4),
  );

  assert!(
    hemi.is_some_and(|hemi| (hemi - OPEN_SKY).abs() < 1e-4),
    "the open sky estimated: {hemi:?}"
  );
}

#[test]
fn reports_no_camera_hemi_for_a_level_without_an_estimator() {
  let hemi: Option<f32> = advance_until(TestLevelSource::default(), QUIET, |hemi| hemi.is_some());

  assert_eq!(hemi, None);
}

const EYE: Vec3 = Vec3::new(0.0, 1.0, 0.0);

fn roofed(lights: &[LevelLight]) -> Arc<HemiEstimator> {
  let corners: [Vec3; 4] = [
    Vec3::new(-50.0, 3.0, -50.0),
    Vec3::new(50.0, 3.0, -50.0),
    Vec3::new(50.0, 3.0, 50.0),
    Vec3::new(-50.0, 3.0, 50.0),
  ];

  Arc::new(HemiEstimator::new(
    Arc::new(BvhTracer::new(&corners, &[[0, 2, 1], [0, 3, 2]])),
    lights,
  ))
}

fn estimated(hemi: Arc<HemiEstimator>) -> CameraHemi {
  let source: Arc<dyn WorldSceneSource> = Arc::new(TestLevelSource {
    hemi: Some(hemi),
    ..TestLevelSource::default()
  });
  let mut camera: CameraHemi = CameraHemi::read(&source, &create_workers());
  let unestimated: f32 = 0.5;
  let started: Instant = Instant::now();

  while camera.get_smooth().is_none_or(|smooth| smooth == unestimated) {
    assert!(started.elapsed() < WAIT, "no estimate came");
    camera.advance(EYE, started.elapsed());
    std::thread::sleep(Duration::from_millis(2));
  }

  camera
}

// Lamps do not make a hall count as outdoors.
#[test]
fn stands_indoors_under_a_roof_however_bright_its_lamps() {
  let lamp: LevelLight = LevelLight {
    attenuation_constant: 1.0,
    attenuation_linear: 0.0,
    attenuation_quadratic: 0.0,
    diffuse: Vector3d::new(1.0, 1.0, 1.0),
    direction: Vector3d::new(0.0, -1.0, 0.0),
    energy: 1.0,
    falloff: 0.0,
    kind: LevelLight::KIND_POINT,
    level: 0,
    position: Vector3d::new(1.5, 1.0, 0.0),
    range: 10.0,
    range_squared: 100.0,
    triangle: [0; 3].map(|_| Vector3d::new(0.0, 0.0, 0.0)),
  };
  let lamplit: CameraHemi = estimated(roofed(&[lamp]));
  let dark: CameraHemi = estimated(roofed(&[]));

  assert!(dark.is_indoors());
  assert!(lamplit.is_indoors());
  assert_eq!(lamplit.get_smooth(), dark.get_smooth());
  assert_eq!(lamplit.get_open_sky(), dark.get_open_sky());
}
