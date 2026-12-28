//! Fast and slow zones by the driving camera, as `CCustomZone::shedule_Update` switches them.

use std::sync::Arc;
use std::time::{Duration, Instant};

use xray_spawn::SpawnId;
use xrf_collections::{HashMap, HashSet};
use xrf_engine_target::XrayEngine;
use xrf_math::glam::{Mat4, Vec3};
use xrf_renderer_contract::{RenderSceneFrame, RenderSceneId, RenderViewportId, RenderWorld};
use xrf_streaming::LoadWorkers;

use crate::host::world_level_source::WorldLevelSource;
use crate::host::zone::world_level_zones::WorldLevelZones;
use crate::host::zone::world_zone::WorldZone;
use crate::level::effects::level_object_motions::LevelObjectMotions;
use crate::level::effects::zone_fast_modes::ZoneFastModes;
use crate::tests::fixtures::{SilentSink, TestLevelSource};
use crate::tests::level::level_object_motions::create_line_motion;
use crate::tests::test_workers::create_workers;
use crate::world::World;

const WAIT: Duration = Duration::from_secs(5);

fn zone() -> WorldZone {
  WorldZone {
    id: SpawnId(4),
    transform: Mat4::IDENTITY,
    motion: None,
    center: Vec3::Y,
    radius: 5.0,
  }
}

fn source(engine: XrayEngine, zones: Vec<WorldZone>) -> Arc<dyn WorldLevelSource> {
  Arc::new(TestLevelSource {
    zones: WorldLevelZones { engine, zones },
    motions: HashMap::from([(String::from("line.anm"), create_line_motion())]),
    ..TestLevelSource::default()
  })
}

fn switch_until(
  modes: &mut ZoneFastModes,
  motions: &mut LevelObjectMotions,
  eye: Vec3,
  until: impl Fn(&ZoneFastModes) -> bool,
) {
  let started: Instant = Instant::now();

  loop {
    modes.advance(eye, motions);

    if until(modes) || started.elapsed() > WAIT {
      return;
    }

    std::thread::sleep(Duration::from_millis(5));
  }
}

fn outside(metres: f32) -> Vec3 {
  Vec3::new(5.0 + metres, 1.0, 0.0)
}

// The limits are 50 m outside the sphere on the vanilla engine and 100 m on the extended one.
#[test]
fn slows_a_zone_past_its_engines_fast_distance_outside_its_sphere() {
  for (engine, distance) in [(XrayEngine::Vanilla, 50.0), (XrayEngine::Extended, 100.0)] {
    let workers: LoadWorkers = create_workers();
    let source: Arc<dyn WorldLevelSource> = source(engine, vec![zone()]);
    let mut modes: ZoneFastModes = ZoneFastModes::start(&source, &workers);
    let mut motions: LevelObjectMotions = LevelObjectMotions::new(&source, &workers);

    switch_until(&mut modes, &mut motions, outside(distance + 1.0), |modes| {
      modes.is_slow(SpawnId(4))
    });
    assert!(modes.is_slow(SpawnId(4)), "{engine:?} past {distance} m");

    modes.advance(outside(distance - 1.0), &mut motions);
    assert!(!modes.is_slow(SpawnId(4)), "{engine:?} within {distance} m");
    assert!(modes.list_slow().is_empty());
  }
}

// On the vanilla engine slow mode turns off only a torrid zone's light.
#[test]
fn stops_a_slow_zones_idle_on_the_extended_engine_alone() {
  for (engine, is_stopped) in [(XrayEngine::Vanilla, false), (XrayEngine::Extended, true)] {
    let workers: LoadWorkers = create_workers();
    let source: Arc<dyn WorldLevelSource> = source(engine, vec![zone()]);
    let mut modes: ZoneFastModes = ZoneFastModes::start(&source, &workers);
    let mut motions: LevelObjectMotions = LevelObjectMotions::new(&source, &workers);

    switch_until(&mut modes, &mut motions, outside(500.0), |modes| {
      modes.is_slow(SpawnId(4))
    });
    assert!(modes.is_slow(SpawnId(4)), "{engine:?}");
    assert_eq!(modes.is_idle_stopped(SpawnId(4)), is_stopped, "{engine:?}");
  }
}

// `net_Spawn` makes every zone fast, so none is slow before the zones are read.
#[test]
fn runs_every_zone_fast_until_its_zones_are_read() {
  let workers: LoadWorkers = create_workers();
  let source: Arc<dyn WorldLevelSource> = source(XrayEngine::Extended, vec![zone()]);
  let mut modes: ZoneFastModes = ZoneFastModes::start(&source, &workers);
  let mut motions: LevelObjectMotions = LevelObjectMotions::new(&source, &workers);

  assert!(!modes.is_slow(SpawnId(4)));
  assert!(!modes.is_idle_stopped(SpawnId(4)));

  switch_until(&mut modes, &mut motions, outside(500.0), |modes| {
    modes.is_slow(SpawnId(4))
  });
  assert!(modes.is_slow(SpawnId(4)));
  assert!(!modes.is_slow(SpawnId(5)));
}

// `line.anm` puts the zone 3 m along x after a second, though it spawned 500 m away.
#[test]
fn measures_a_moving_zone_where_its_motion_carries_it() {
  let workers: LoadWorkers = create_workers();
  let source: Arc<dyn WorldLevelSource> = source(
    XrayEngine::Extended,
    vec![WorldZone {
      transform: Mat4::from_translation(Vec3::new(500.0, 0.0, 0.0)),
      motion: Some(String::from("line.anm")),
      ..zone()
    }],
  );
  let mut modes: ZoneFastModes = ZoneFastModes::start(&source, &workers);
  let mut motions: LevelObjectMotions = LevelObjectMotions::new(&source, &workers);

  motions.prepare(Duration::from_secs(1));
  // The zone is slow a kilometre away, stays slow while its motion is read, and is fast once the motion brings it near.
  switch_until(&mut modes, &mut motions, Vec3::new(-1000.0, 1.0, 0.0), |modes| {
    modes.is_slow(SpawnId(4))
  });
  assert!(modes.is_slow(SpawnId(4)));
  switch_until(&mut modes, &mut motions, Vec3::new(3.0, 1.0, 0.0), |modes| {
    !modes.is_slow(SpawnId(4))
  });
  assert!(!modes.is_slow(SpawnId(4)));

  modes.advance(Vec3::new(503.0, 1.0, 0.0), &mut motions);
  assert!(modes.is_slow(SpawnId(4)));
}

// A viewport not yet drawn has its camera at the origin, a kilometre from the far zone and inside the near one.
#[test]
fn names_the_slow_zones_in_the_scene_frame() {
  let mut world: World = World::new(create_workers());
  let viewport: RenderViewportId = RenderViewportId(1);
  let far: WorldZone = WorldZone {
    id: SpawnId(9),
    transform: Mat4::from_translation(Vec3::new(1000.0, 0.0, 0.0)),
    ..zone()
  };

  world.attach(viewport, Box::new(SilentSink));
  world
    .show_level(
      viewport,
      Some(Arc::new(TestLevelSource {
        zones: WorldLevelZones {
          engine: XrayEngine::Vanilla,
          zones: vec![zone(), far],
        },
        ..TestLevelSource::default()
      })),
    )
    .expect("the level shown");

  let started: Instant = Instant::now();
  let mut slow: HashSet<SpawnId> = HashSet::new();

  while slow.is_empty() && started.elapsed() < WAIT {
    let frames: HashMap<RenderSceneId, RenderSceneFrame> = world.advance_scenes(Instant::now(), HashMap::new());

    slow = frames.into_values().flat_map(|frame| frame.slow_zones).collect();
    std::thread::sleep(Duration::from_millis(5));
  }

  assert_eq!(slow, HashSet::from([SpawnId(9)]));
}

// The zone's place and rotation move its sphere: `distance_to(XFORM().transform_tiny(s.P)) - s.R`.
#[test]
fn measures_how_far_a_point_stands_outside_a_zones_sphere() {
  let zone: WorldZone = WorldZone {
    center: Vec3::Z,
    ..zone()
  };
  let at: Mat4 = Mat4::from_translation(Vec3::new(10.0, 0.0, 0.0));
  // A quarter turn about the vertical moves the sphere a metre along `+x` instead of `+z`.
  let turned: Mat4 = at * Mat4::from_rotation_y(std::f32::consts::FRAC_PI_2);

  assert!((zone.get_distance(&at, Vec3::new(10.0, 0.0, 9.0)) - 3.0).abs() < 1e-5);
  assert!((zone.get_distance(&turned, Vec3::new(19.0, 0.0, 0.0)) - 3.0).abs() < 1e-5);
  // Inside the sphere the distance is negative.
  assert!(zone.get_distance(&at, Vec3::new(10.0, 0.0, 2.0)) < 0.0);
}
