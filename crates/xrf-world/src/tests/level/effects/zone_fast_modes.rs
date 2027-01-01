//! Fast and slow zones by the driving camera, as `CCustomZone::shedule_Update` switches them.

use std::sync::Arc;
use std::time::{Duration, Instant};

use xray_spawn::SpawnId;
use xrf_collections::HashMap;
use xrf_engine_target::XrayEngine;
use xrf_math::Vector3d;
use xrf_math::glam::{Mat4, Vec3};
use xrf_renderer_contract::{RenderLightState, RenderSceneFrame, RenderSceneId, RenderViewportId, RenderWorld};
use xrf_streaming::LoadWorkers;
use xrf_visual::{LightDescription, LightKind, LightSource};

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

fn far_zone(id: SpawnId) -> WorldZone {
  WorldZone {
    id,
    transform: Mat4::from_translation(Vec3::new(1000.0, 0.0, 0.0)),
    ..zone()
  }
}

fn light_of(range: f32, source: LightSource) -> LightDescription {
  LightDescription {
    kind: LightKind::Point,
    position: Vector3d::ZERO,
    direction: Vector3d::new(0.0, 0.0, 1.0),
    right: Vector3d::new(1.0, 0.0, 0.0),
    color: [1.0; 3],
    range,
    range_jitter: 0.0,
    cone: 0.0,
    near: 0.0,
    projector: None,
    animator: None,
    animator_scale: 1.0,
    is_shadowed: false,
    source,
    volumetric: None,
  }
}

fn zone_light(range: f32, id: SpawnId) -> LightDescription {
  light_of(
    range,
    LightSource::Zone {
      id,
      motion: None,
      is_lit_in_slow_mode: false,
    },
  )
}

/// Shows a level and returns the shares of its scene's lights, by ascending range, once they are as `expected`, or the
/// last ones after a while.
fn share_lights(source: TestLevelSource, expected: &[f32]) -> Vec<f32> {
  let mut world: World = World::new(create_workers());
  let viewport: RenderViewportId = RenderViewportId(1);

  world.attach(viewport, Box::new(SilentSink));
  world
    .show_level(viewport, Some(Arc::new(source)))
    .expect("the level shown");

  let started: Instant = Instant::now();

  loop {
    let frames: HashMap<RenderSceneId, RenderSceneFrame> = world.advance_scenes(Instant::now(), HashMap::new());
    let mut states: Vec<RenderLightState> = frames
      .into_values()
      .flat_map(|frame| frame.light_states.into_values())
      .collect();

    states.sort_by(|a, b| a.range.total_cmp(&b.range));

    let shares: Vec<f32> = states.iter().map(|state| state.share).collect();

    if shares == expected || started.elapsed() > WAIT {
      return shares;
    }

    std::thread::sleep(Duration::from_millis(5));
  }
}

// A viewport not yet drawn has its camera at the origin, a kilometre from the far zone and inside the near one.
#[test]
fn puts_out_the_lights_of_slow_zones_in_the_scene_frame() {
  let source: TestLevelSource = TestLevelSource {
    zones: WorldLevelZones {
      engine: XrayEngine::Vanilla,
      zones: vec![zone(), far_zone(SpawnId(9))],
    },
    lights: Some(vec![zone_light(1.0, SpawnId(4)), zone_light(2.0, SpawnId(9))]),
    ..TestLevelSource::default()
  };
  let expected: [f32; 2] = [1.0, 0.0];

  assert_eq!(share_lights(source, &expected), expected);
}

// A campfire is a zone that runs slow too, but its light follows its switching alone.
#[test]
fn keeps_the_light_of_a_slow_campfire() {
  let source: TestLevelSource = TestLevelSource {
    zones: WorldLevelZones {
      engine: XrayEngine::Vanilla,
      zones: vec![far_zone(SpawnId(7)), far_zone(SpawnId(9))],
    },
    lights: Some(vec![
      light_of(1.0, LightSource::Campfire { id: SpawnId(7) }),
      zone_light(2.0, SpawnId(9)),
    ]),
    ..TestLevelSource::default()
  };
  let expected: [f32; 2] = [1.0, 0.0];

  assert_eq!(share_lights(source, &expected), expected);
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
