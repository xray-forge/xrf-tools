//! A scene moved to a newer source of its level keeps its id and viewers, and reads again only the parts named.

use std::sync::Arc;
use std::time::{Duration, Instant};

use xray_spawn::SpawnId;
use xrf_collections::HashMap;
use xrf_math::Vector3d;
use xrf_math::glam::{Vec2, Vec3};
use xrf_renderer_contract::{
  LevelPart, LevelParts, RenderLevelPart, RenderLevelSource, RenderParticleSimulation, RenderParticleStep,
  RenderParticles, RenderSceneFrame, RenderSceneId, RenderSceneUpdate, RenderStreamingProgress, RenderViewportId,
  RenderWorld,
};
use xrf_visual::{LightDescription, LightKind, LightSource};

use crate::host::world_level_source::WorldLevelSource;
use crate::tests::fixtures::{SilentSink, TestLevelReads, TestLevelSource};
use crate::tests::test_workers::create_workers;
use crate::world::World;

const WAIT: Duration = Duration::from_secs(10);

const QUIET: Duration = Duration::from_millis(100);

fn source(reads: &Arc<TestLevelReads>) -> Arc<dyn WorldLevelSource> {
  Arc::new(TestLevelSource {
    key: Some(String::from("zaton")),
    reads: Arc::clone(reads),
    ..TestLevelSource::default()
  })
}

fn is_answered(progress: &RenderStreamingProgress) -> bool {
  progress.done.contains_all(&[
    LevelPart::Spawn,
    LevelPart::Lights,
    LevelPart::Grass,
    LevelPart::Particles,
  ])
}

fn advance_until_read(
  world: &mut World,
  reads: &TestLevelReads,
  expected: [u32; 5],
) -> (HashMap<RenderSceneId, RenderSceneFrame>, Vec<RenderSceneUpdate>) {
  let started: Instant = Instant::now();
  let mut posted: Vec<RenderSceneUpdate> = Vec::new();

  loop {
    let mut frames: HashMap<RenderSceneId, RenderSceneFrame> = world.advance_scenes(Instant::now(), HashMap::new());
    let is_answered: bool = frames.values().all(|frame| is_answered(&frame.streaming));

    for frame in frames.values_mut() {
      posted.append(&mut frame.updates);
    }

    if (reads.count() == expected && is_answered) || started.elapsed() > WAIT {
      return (frames, posted);
    }

    std::thread::sleep(Duration::from_millis(2));
  }
}

fn advance_until_posted(world: &mut World, is_posted: fn(&[RenderSceneUpdate]) -> bool) -> Vec<RenderSceneUpdate> {
  let started: Instant = Instant::now();
  let mut posted: Vec<RenderSceneUpdate> = Vec::new();

  while !is_posted(&posted) && started.elapsed() <= WAIT {
    for frame in world.advance_scenes(Instant::now(), HashMap::new()).values_mut() {
      posted.append(&mut frame.updates);
    }

    std::thread::sleep(Duration::from_millis(2));
  }

  posted
}

fn is_grass_posted(updates: &[RenderSceneUpdate]) -> bool {
  updates
    .iter()
    .any(|update| matches!(update, RenderSceneUpdate::SetPart(RenderLevelPart::Grass(_))))
}

fn is_helpers_posted(updates: &[RenderSceneUpdate]) -> bool {
  updates
    .iter()
    .any(|update| matches!(update, RenderSceneUpdate::SetPart(RenderLevelPart::Helpers(_))))
}

fn is_particles_posted(updates: &[RenderSceneUpdate]) -> bool {
  updates
    .iter()
    .any(|update| matches!(update, RenderSceneUpdate::SetPart(RenderLevelPart::Particles(_))))
}

fn is_ai_map_posted(updates: &[RenderSceneUpdate]) -> bool {
  updates
    .iter()
    .any(|update| matches!(update, RenderSceneUpdate::SetPart(RenderLevelPart::AiMap(_))))
}
fn show(reads: &Arc<TestLevelReads>) -> (World, RenderViewportId, RenderSceneId) {
  show_from(reads, source(reads))
}

// The scene's progress does not cover the helpers and the AI map, so wait for them here; a slow worker would otherwise
// post them in a frame a test reads later.
fn show_from(
  reads: &Arc<TestLevelReads>,
  source: Arc<dyn WorldLevelSource>,
) -> (World, RenderViewportId, RenderSceneId) {
  let mut world: World = World::new(create_workers());
  let viewport: RenderViewportId = RenderViewportId(1);

  world.attach(viewport, Box::new(SilentSink));

  let scene: RenderSceneId = world.show_level(viewport, Some(source)).expect("the level shown");
  let (_, mut posted) = advance_until_read(&mut world, reads, [1, 1, 1, 1, 1]);

  for is_posted in [is_helpers_posted, is_ai_map_posted] {
    if !is_posted(&posted) {
      posted.extend(advance_until_posted(&mut world, is_posted));
    }
  }

  assert_eq!(reads.count(), [1, 1, 1, 1, 1]);
  assert!(is_grass_posted(&posted), "the grass is posted once read");
  assert!(is_helpers_posted(&posted), "the helpers are posted once read");
  assert!(is_ai_map_posted(&posted), "the AI map is posted once read");

  (world, viewport, scene)
}

#[test]
fn a_next_source_keeps_the_scene_its_viewers_and_everything_drawn() {
  let reads: Arc<TestLevelReads> = Arc::default();
  let (mut world, viewport, scene) = show(&reads);
  let next: Arc<dyn WorldLevelSource> = source(&reads);

  assert_eq!(
    world.reload_scene("zaton", Arc::clone(&next), LevelParts::NONE),
    Some(scene)
  );
  assert_eq!(world.get_asked_scene(viewport), Some(scene));

  std::thread::sleep(QUIET);

  let frames: HashMap<RenderSceneId, RenderSceneFrame> = world.advance_scenes(Instant::now(), HashMap::new());

  assert_eq!(frames.keys().copied().collect::<Vec<_>>(), vec![scene]);
  assert!(Arc::ptr_eq(
    &frames[&scene].source,
    &(Arc::clone(&next) as Arc<dyn RenderLevelSource>)
  ));
  assert!(frames[&scene].updates.is_empty());
  // A reload without parts reads nothing again.
  assert_eq!(reads.count(), [1, 1, 1, 1, 1]);
}

#[test]
fn a_reload_naming_nothing_posts_nothing_however_late_the_helpers_came() {
  // The helpers arrive late, as on a loaded machine, but within `QUIET`, so before the frame this test reads.
  let reads: Arc<TestLevelReads> = Arc::default();
  let slow: Arc<dyn WorldLevelSource> = Arc::new(TestLevelSource {
    key: Some(String::from("zaton")),
    reads: Arc::clone(&reads),
    helpers_delay: QUIET / 2,
    ..TestLevelSource::default()
  });
  let (mut world, _, scene) = show_from(&reads, slow);

  assert_eq!(
    world.reload_scene("zaton", source(&reads), LevelParts::NONE),
    Some(scene)
  );

  std::thread::sleep(QUIET);

  let frames: HashMap<RenderSceneId, RenderSceneFrame> = world.advance_scenes(Instant::now(), HashMap::new());

  assert!(
    frames[&scene].updates.is_empty(),
    "the first show's helpers were drained before the reload"
  );
}

#[test]
fn a_reload_naming_nothing_posts_nothing_however_late_the_ai_map_came() {
  let reads: Arc<TestLevelReads> = Arc::default();
  let slow: Arc<dyn WorldLevelSource> = Arc::new(TestLevelSource {
    key: Some(String::from("zaton")),
    reads: Arc::clone(&reads),
    ai_map_delay: QUIET / 2,
    ..TestLevelSource::default()
  });
  let (mut world, _, scene) = show_from(&reads, slow);

  assert_eq!(
    world.reload_scene("zaton", source(&reads), LevelParts::NONE),
    Some(scene)
  );

  std::thread::sleep(QUIET);

  let frames: HashMap<RenderSceneId, RenderSceneFrame> = world.advance_scenes(Instant::now(), HashMap::new());

  assert!(
    frames[&scene].updates.is_empty(),
    "the first show's AI map was drained before the reload"
  );
}

#[test]
fn a_reload_reads_again_only_what_it_names() {
  let reads: Arc<TestLevelReads> = Arc::default();
  let (mut world, _, scene) = show(&reads);

  let weather: LevelParts = LevelParts::NONE.with(LevelPart::Weather);

  assert_eq!(world.reload_scene("zaton", source(&reads), weather), Some(scene));
  advance_until_read(&mut world, &reads, [1, 2, 1, 1, 1]);
  std::thread::sleep(QUIET);
  assert_eq!(reads.count(), [1, 2, 1, 1, 1]);

  let spawn_and_lights: LevelParts = LevelParts::NONE.with(LevelPart::Spawn).with(LevelPart::Lights);

  assert_eq!(
    world.reload_scene("zaton", source(&reads), spawn_and_lights),
    Some(scene)
  );
  advance_until_read(&mut world, &reads, [2, 2, 2, 1, 1]);
  std::thread::sleep(QUIET);
  assert_eq!(reads.count(), [2, 2, 2, 1, 1]);

  let particles: LevelParts = LevelParts::NONE.with(LevelPart::Particles);

  assert_eq!(world.reload_scene("zaton", source(&reads), particles), Some(scene));

  let (_, posted) = advance_until_read(&mut world, &reads, [2, 2, 2, 2, 1]);

  std::thread::sleep(QUIET);
  assert_eq!(reads.count(), [2, 2, 2, 2, 1]);
  // A reload that does not name the grass leaves it drawn.
  assert!(!is_grass_posted(&posted));
}

fn take_simulation(world: &mut World) -> Arc<dyn RenderParticleSimulation> {
  advance_until_posted(world, is_particles_posted)
    .into_iter()
    .find_map(|update| match update {
      RenderSceneUpdate::SetPart(RenderLevelPart::Particles(particles)) => Some(particles.simulation),
      _ => None,
    })
    .expect("the level's particles are posted")
}

fn count_effects(simulation: &dyn RenderParticleSimulation) -> u32 {
  let step: RenderParticleStep<'_> = RenderParticleStep {
    time: Duration::ZERO,
    eye: Vec3::ZERO,
    frustums: &[],
    is_parallel: false,
  };

  simulation.simulate(&step, &mut RenderParticles::default()).effects
}

// The renderer steps the old simulation until the new one reaches it, so a reload leaves it alone outside a frame.
#[test]
fn a_reload_ends_the_particles_before_it_with_the_next_frame() {
  let particles: LevelParts = LevelParts::NONE.with(LevelPart::Particles);
  let burning: Arc<dyn WorldLevelSource> = Arc::new(TestLevelSource {
    key: Some(String::from("zaton")),
    particles: Some(String::from("fog")),
    ..TestLevelSource::default()
  });
  let (mut world, _, _) = show(&Arc::default());

  world.reload_scene("zaton", Arc::clone(&burning), particles);

  let before: Arc<dyn RenderParticleSimulation> = take_simulation(&mut world);

  assert_eq!(count_effects(&*before), 1);

  world.reload_scene("zaton", Arc::clone(&burning), particles);
  world.reload_scene("zaton", burning, particles);
  assert_eq!(count_effects(&*before), 1);

  let after: Arc<dyn RenderParticleSimulation> = take_simulation(&mut world);

  assert_eq!(count_effects(&*before), 0);
  assert_eq!(count_effects(&*after), 1);
}

fn light_at(x: f32, source: LightSource) -> LightDescription {
  LightDescription {
    kind: LightKind::Point,
    position: Vector3d::new(x, 1.0, 2.0),
    direction: Vector3d::new(0.0, 0.0, -1.0),
    right: Vector3d::new(1.0, 0.0, 0.0),
    color: [1.0; 3],
    range: 5.0,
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

// A handle names one light for good, so the scene forgets the shadows of the old ones.
#[test]
fn a_lights_reload_removes_the_old_lights_and_places_the_new_at_handles_of_their_own() {
  let reads: Arc<TestLevelReads> = Arc::default();
  let lit: Arc<dyn WorldLevelSource> = Arc::new(TestLevelSource {
    key: Some(String::from("zaton")),
    reads: Arc::clone(&reads),
    lights: Some(vec![
      light_at(3.0, LightSource::Campfire { id: SpawnId(7) }),
      light_at(4.0, LightSource::Lamp),
    ]),
    ..TestLevelSource::default()
  });
  let (mut world, _, _) = show_from(&reads, Arc::clone(&lit));

  world.reload_scene("zaton", lit, LevelParts::NONE.with(LevelPart::Lights));

  let posted: Vec<RenderSceneUpdate> = advance_until_posted(&mut world, |updates| {
    updates
      .iter()
      .any(|update| matches!(update, RenderSceneUpdate::SetLight { .. }))
  });

  let [
    RenderSceneUpdate::RemoveLight(old_campfire),
    RenderSceneUpdate::RemoveLight(old_lamp),
    RenderSceneUpdate::SetPart(RenderLevelPart::DrySpots(spots)),
    RenderSceneUpdate::SetLight { handle: campfire, .. },
    RenderSceneUpdate::SetLight { handle: lamp, .. },
  ] = &posted[..]
  else {
    panic!("{} updates in another order", posted.len());
  };

  assert_eq!(spots[..], [Vec2::new(3.0, 2.0)]);
  assert!(
    ![old_campfire, old_lamp]
      .iter()
      .any(|old| [campfire, lamp].contains(old))
  );
}

#[test]
fn a_grass_reload_reads_the_grass_alone_and_replaces_it() {
  let reads: Arc<TestLevelReads> = Arc::default();
  let (mut world, viewport, scene) = show(&reads);
  let grass: LevelParts = LevelParts::NONE.with(LevelPart::Grass);

  assert_eq!(world.reload_scene("zaton", source(&reads), grass), Some(scene));

  let (frames, mut posted) = advance_until_read(&mut world, &reads, [1, 1, 1, 1, 2]);

  std::thread::sleep(QUIET);

  let after: HashMap<RenderSceneId, RenderSceneFrame> = world.advance_scenes(Instant::now(), HashMap::new());

  posted.extend(after.into_values().flat_map(|frame| frame.updates));

  assert_eq!(reads.count(), [1, 1, 1, 1, 2]);
  assert_eq!(frames.keys().copied().collect::<Vec<_>>(), vec![scene]);
  assert_eq!(world.get_asked_scene(viewport), Some(scene));
  // Only the grass is posted again, and nothing else is removed or read.
  assert!(
    matches!(
      posted.as_slice(),
      [RenderSceneUpdate::SetPart(RenderLevelPart::Grass(None))]
    ),
    "posted {} updates",
    posted.len()
  );
}

#[test]
fn reopening_a_scene_streams_it_afresh_for_its_viewers() {
  let reads: Arc<TestLevelReads> = Arc::default();
  let (mut world, viewport, scene) = show(&reads);
  let reopened: RenderSceneId = world.reopen_scene("zaton", source(&reads)).expect("the scene reopened");

  assert_ne!(reopened, scene);
  assert_eq!(world.get_asked_scene(viewport), Some(reopened));

  let (frames, _) = advance_until_read(&mut world, &reads, [2, 2, 2, 2, 2]);

  assert_eq!(frames.keys().copied().collect::<Vec<_>>(), vec![reopened]);
  assert_eq!(frames[&reopened].driver, Some(viewport));
  assert_eq!(reads.count(), [2, 2, 2, 2, 2]);
}

#[test]
fn a_key_no_scene_has_moves_nothing() {
  let reads: Arc<TestLevelReads> = Arc::default();
  let (mut world, _, _) = show(&reads);

  assert_eq!(world.reload_scene("jupiter", source(&reads), LevelParts::NONE), None);
  assert_eq!(world.reopen_scene("jupiter", source(&reads)), None);
}
