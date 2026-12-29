//! Scenes shown by viewports: one per open level, shared by its viewports and driven by the first.

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use xrf_collections::HashMap;
use xrf_renderer_contract::{
  RenderSceneFeedback, RenderSceneFrame, RenderSceneId, RenderViewInput, RenderViewOptions, RenderViewportId,
  RenderWorld,
};

use crate::host::world_host_pause::WorldHostPause;
use crate::host::world_host_view::WorldHostView;
use crate::host::world_level_source::WorldLevelSource;
use crate::host::world_view_provider::WorldViewProvider;
use crate::tests::fixtures::{HeldViewProvider, NoSkies, SilentSink, TestLevelReads, TestLevelSource};
use crate::tests::test_workers::create_workers;
use crate::world::World;

fn source(key: Option<&str>) -> Arc<dyn WorldLevelSource> {
  Arc::new(TestLevelSource {
    key: key.map(String::from),
    ..TestLevelSource::default()
  })
}

fn list_drivers(world: &mut World) -> HashMap<RenderSceneId, Option<RenderViewportId>> {
  world
    .advance_scenes(Instant::now(), HashMap::new())
    .into_iter()
    .map(|(id, frame): (RenderSceneId, RenderSceneFrame)| (id, frame.driver))
    .collect()
}

#[test]
fn hears_the_pinned_viewport_whatever_takes_the_focus_until_let_go() {
  let mut world: World = World::new(create_workers());
  let (recorded, other) = (RenderViewportId(1), RenderViewportId(2));

  world.attach(recorded, Box::new(SilentSink));
  world.attach(other, Box::new(SilentSink));
  world.set_listener(recorded);
  world.pin_listener(Some(recorded));
  world.set_listener(other);

  assert_eq!(world.get_listener(), Some(recorded));

  world.pin_listener(None);

  assert_eq!(world.get_listener(), Some(other));

  world.pin_listener(Some(recorded));
  world.detach(recorded);

  assert_eq!(world.get_listener(), Some(other));
}

#[test]
fn viewports_showing_one_opening_share_its_scene_driven_by_the_first() {
  let mut world: World = World::new(create_workers());
  let (first, second) = (RenderViewportId(1), RenderViewportId(2));

  world.attach(first, Box::new(SilentSink));
  world.attach(second, Box::new(SilentSink));

  world.show_level(first, Some(source(Some("zaton"))));
  world.show_level(second, Some(source(Some("zaton"))));

  let drivers: HashMap<RenderSceneId, Option<RenderViewportId>> = list_drivers(&mut world);

  assert_eq!(drivers.len(), 1);
  assert_eq!(drivers.values().next(), Some(&Some(first)));

  // When the first leaves, the second drives the same scene.
  world.detach(first);

  let after: HashMap<RenderSceneId, Option<RenderViewportId>> = list_drivers(&mut world);

  assert_eq!(after.keys().collect::<Vec<_>>(), drivers.keys().collect::<Vec<_>>());
  assert_eq!(after.values().next(), Some(&Some(second)));

  // When the last leaves, the scene goes too.
  world.detach(second);
  assert!(list_drivers(&mut world).is_empty());
}

#[test]
fn viewports_sharing_a_scene_read_its_weather_once() {
  let mut world: World = World::new(create_workers());
  let reads: Arc<TestLevelReads> = Arc::default();
  let (first, second) = (RenderViewportId(1), RenderViewportId(2));
  let counted = || -> Arc<dyn WorldLevelSource> {
    Arc::new(TestLevelSource {
      key: Some(String::from("zaton")),
      reads: Arc::clone(&reads),
      ..TestLevelSource::default()
    })
  };

  world.attach(first, Box::new(SilentSink));
  world.attach(second, Box::new(SilentSink));

  world.show_level(first, Some(counted()));
  world.show_level(second, Some(counted()));

  let started: Instant = Instant::now();

  while reads.weather.load(Ordering::SeqCst) == 0 && started.elapsed() < Duration::from_secs(10) {
    list_drivers(&mut world);
    std::thread::sleep(Duration::from_millis(2));
  }

  // After time for another read, neither viewport has read the weather again, since it belongs to the scene.
  std::thread::sleep(Duration::from_millis(100));
  list_drivers(&mut world);

  assert_eq!(reads.weather.load(Ordering::SeqCst), 1);
}

#[test]
fn sources_sharing_nothing_stream_scenes_of_their_own() {
  let mut world: World = World::new(create_workers());
  let (first, second) = (RenderViewportId(1), RenderViewportId(2));

  world.attach(first, Box::new(SilentSink));
  world.attach(second, Box::new(SilentSink));

  world.show_level(first, Some(source(None)));
  world.show_level(second, Some(source(None)));

  assert_eq!(list_drivers(&mut world).len(), 2);
}

#[test]
fn showing_another_level_leaves_the_last_scene() {
  let mut world: World = World::new(create_workers());
  let viewport: RenderViewportId = RenderViewportId(1);

  world.attach(viewport, Box::new(SilentSink));

  world.show_level(viewport, Some(source(Some("zaton"))));

  let before: Vec<RenderSceneId> = list_drivers(&mut world).into_keys().collect();

  world.show_level(viewport, Some(source(Some("jupiter"))));

  let after: Vec<RenderSceneId> = list_drivers(&mut world).into_keys().collect();

  assert_eq!(after.len(), 1);
  assert_ne!(after, before);

  world.show_level(viewport, None);
  assert!(list_drivers(&mut world).is_empty());
}

// A level without a key always streams anew.
#[test]
fn showing_the_shown_level_again_keeps_its_scene() {
  let mut world: World = World::new(create_workers());
  let reads: Arc<TestLevelReads> = Arc::default();
  let viewport: RenderViewportId = RenderViewportId(1);
  let counted = |key: Option<&str>| -> Arc<dyn WorldLevelSource> {
    Arc::new(TestLevelSource {
      key: key.map(String::from),
      reads: Arc::clone(&reads),
      ..TestLevelSource::default()
    })
  };

  world.attach(viewport, Box::new(SilentSink));

  let shown: Option<RenderSceneId> = world.show_level(viewport, Some(counted(Some("zaton"))));
  let started: Instant = Instant::now();

  while reads.count()[1..3].contains(&0) && started.elapsed() < Duration::from_secs(10) {
    list_drivers(&mut world);
    std::thread::sleep(Duration::from_millis(2));
  }

  assert_eq!(world.show_level(viewport, Some(counted(Some("zaton")))), shown);
  // After time for another read, the kept scene has read its weather and spawn only once.
  std::thread::sleep(Duration::from_millis(100));
  list_drivers(&mut world);
  assert_eq!(reads.count()[1..3], [1, 1]);

  assert_ne!(world.show_level(viewport, Some(counted(None))), shown);
}

#[test]
fn restarting_the_scenes_streams_each_again_under_its_id_and_driver() {
  let mut world: World = World::new(create_workers());
  let viewport: RenderViewportId = RenderViewportId(1);

  world.attach(viewport, Box::new(SilentSink));

  world.show_level(viewport, Some(source(Some("zaton"))));

  let before: HashMap<RenderSceneId, RenderSceneFrame> = world.advance_scenes(Instant::now(), HashMap::new());

  // Makes the restarted streaming start later than the first on any clock.
  std::thread::sleep(Duration::from_millis(1));
  world.restart_scenes();

  let after: HashMap<RenderSceneId, RenderSceneFrame> = world.advance_scenes(Instant::now(), HashMap::new());

  assert_eq!(after.keys().collect::<Vec<_>>(), before.keys().collect::<Vec<_>>());

  for (id, frame) in &after {
    assert_eq!(frame.driver, Some(viewport));
    assert!(frame.streaming.started > before[id].streaming.started);
  }
}

#[test]
fn starts_nothing_for_a_viewport_not_attached_or_detached_since() {
  let mut world: World = World::new(create_workers());
  let viewport: RenderViewportId = RenderViewportId(1);

  // A viewport never attached, or already detached, must not start a scene that nothing would release.
  assert_eq!(world.show_level(viewport, Some(source(Some("zaton")))), None);

  world.attach(viewport, Box::new(SilentSink));
  world.detach(viewport);

  assert_eq!(world.show_level(viewport, Some(source(Some("zaton")))), None);
  assert!(list_drivers(&mut world).is_empty());
}

#[test]
fn a_resident_level_streams_with_no_viewport_until_let_go() {
  let mut world: World = World::new(create_workers());
  let viewport: RenderViewportId = RenderViewportId(1);

  world.attach(viewport, Box::new(SilentSink));

  // A level loaded without a viewport streams without a driver.
  let resident: RenderSceneId = world.load_level(source(Some("jupiter")), None);

  assert_eq!(list_drivers(&mut world), HashMap::from_iter([(resident, None)]));

  // A viewport showing the level shares that scene, and leaving keeps it loaded.
  assert_eq!(
    world.show_level(viewport, Some(source(Some("jupiter")))),
    Some(resident)
  );
  assert_eq!(
    list_drivers(&mut world),
    HashMap::from_iter([(resident, Some(viewport))])
  );

  world.show_level(viewport, None);

  assert_eq!(list_drivers(&mut world), HashMap::from_iter([(resident, None)]));

  // Unloaded before it was ready, the scene is dropped.
  world.unload_level(resident);

  assert!(list_drivers(&mut world).is_empty());
}

#[test]
fn a_preloaded_levels_clock_runs_on_as_it_is_shown_by_a_viewport_that_paused_before() {
  let mut world: World = World::new(create_workers());
  let viewport: RenderViewportId = RenderViewportId(1);
  let host: Arc<HeldViewProvider> = Arc::new(HeldViewProvider::default());

  world.attach(viewport, Box::new(SilentSink));
  world.show_level(viewport, Some(source(Some("zaton"))));
  world.set_view_provider(viewport, Arc::clone(&host) as Arc<dyn WorldViewProvider>);

  let start: Instant = Instant::now();
  let options: RenderViewOptions = RenderViewOptions::default();
  let mut frame: u32 = 0;
  // Returns the play time of each scene after `seconds`, with the host paused when `is_paused` is set.
  let mut play = |world: &mut World, seconds: u32, is_paused: bool| -> HashMap<RenderSceneId, Duration> {
    let mut times: HashMap<RenderSceneId, Duration> = HashMap::new();

    host.set(WorldHostView {
      pause: is_paused.then(WorldHostPause::default),
      ..WorldHostView::default()
    });

    for _ in 0..seconds * 10 {
      let now: Instant = start + Duration::from_millis(100) * frame;

      world.advance_view(
        viewport,
        RenderViewInput {
          now,
          delta: Duration::from_millis(100),
          height: 600.0,
          options: &options,
          skies: &mut NoSkies,
          sequence: None,
        },
      );
      times = world
        .advance_scenes(now, HashMap::new())
        .into_iter()
        .map(|(id, frame)| (id, frame.level_time))
        .collect();
      frame += 1;
    }

    times
  };

  play(&mut world, 1, false);
  play(&mut world, 60, true);

  let preloaded: RenderSceneId = world.load_level(source(Some("jupiter")), None);
  let first: Duration = Duration::from_millis(100);

  // The level's first frame is at zero.
  assert_eq!(play(&mut world, 3, false)[&preloaded] + first, Duration::from_secs(3));

  world.show_level(viewport, Some(source(Some("jupiter"))));

  assert_eq!(play(&mut world, 2, false)[&preloaded] + first, Duration::from_secs(5));
  assert_eq!(play(&mut world, 4, true)[&preloaded] + first, Duration::from_secs(5));

  world.show_level(viewport, None);

  assert_eq!(play(&mut world, 1, false)[&preloaded] + first, Duration::from_secs(6));
}

fn tell_ready(world: &mut World, evicted: Option<RenderSceneId>) -> HashMap<RenderSceneId, bool> {
  let ids: Vec<RenderSceneId> = world
    .advance_scenes(Instant::now(), HashMap::new())
    .into_keys()
    .collect();
  let feedback: HashMap<RenderSceneId, RenderSceneFeedback> = ids
    .into_iter()
    .map(|id| {
      let feedback: RenderSceneFeedback = RenderSceneFeedback {
        has_been_ready: true,
        is_evicted: Some(id) == evicted,
        ..RenderSceneFeedback::default()
      };

      (id, feedback)
    })
    .collect();

  world
    .advance_scenes(Instant::now(), feedback)
    .into_iter()
    .map(|(id, frame)| (id, frame.is_released))
    .collect()
}

#[test]
fn keeps_a_ready_level_let_go_released_until_evicted() {
  let mut world: World = World::new(create_workers());
  let viewport: RenderViewportId = RenderViewportId(1);

  world.attach(viewport, Box::new(SilentSink));

  let zaton: RenderSceneId = world
    .show_level(viewport, Some(source(Some("zaton"))))
    .expect("a scene");

  assert_eq!(tell_ready(&mut world, None), HashMap::from_iter([(zaton, false)]));

  world.show_level(viewport, None);

  assert_eq!(
    tell_ready(&mut world, None),
    HashMap::from_iter([(zaton, true)]),
    "released"
  );
  assert_eq!(
    world.show_level(viewport, Some(source(Some("zaton")))),
    Some(zaton),
    "asked again"
  );
  assert_eq!(
    tell_ready(&mut world, Some(zaton)),
    HashMap::from_iter([(zaton, false)]),
    "shown, never evicted"
  );

  world.show_level(viewport, None);
  tell_ready(&mut world, Some(zaton));

  assert!(list_drivers(&mut world).is_empty(), "evicted");
}

// No source can ask for a scene without a key again, so a host showing model after model holds only the last one.
#[test]
fn drops_a_ready_scene_of_no_key_once_let_go() {
  let mut world: World = World::new(create_workers());
  let viewport: RenderViewportId = RenderViewportId(1);

  world.attach(viewport, Box::new(SilentSink));

  let first: RenderSceneId = world.show_level(viewport, Some(source(None))).expect("a scene");

  assert_eq!(tell_ready(&mut world, None), HashMap::from_iter([(first, false)]));

  let second: RenderSceneId = world.show_level(viewport, Some(source(None))).expect("a scene");

  assert_eq!(
    tell_ready(&mut world, None),
    HashMap::from_iter([(second, false)]),
    "the one before went"
  );

  world.show_level(viewport, None);

  assert!(list_drivers(&mut world).is_empty(), "nothing is kept");
}

#[test]
fn a_shown_level_let_go_as_resident_stays_while_shown() {
  let mut world: World = World::new(create_workers());
  let viewport: RenderViewportId = RenderViewportId(1);

  world.attach(viewport, Box::new(SilentSink));

  let shown: RenderSceneId = world
    .show_level(viewport, Some(source(Some("zaton"))))
    .expect("a scene");

  assert_eq!(world.load_level(source(Some("zaton")), None), shown);

  world.unload_level(shown);

  assert_eq!(list_drivers(&mut world), HashMap::from_iter([(shown, Some(viewport))]));
}

#[test]
fn a_forgotten_level_goes_at_once_or_when_its_last_viewport_leaves() {
  let mut world: World = World::new(create_workers());
  let viewport: RenderViewportId = RenderViewportId(1);

  world.attach(viewport, Box::new(SilentSink));

  let zaton: RenderSceneId = world
    .show_level(viewport, Some(source(Some("zaton"))))
    .expect("a scene");

  tell_ready(&mut world, None);
  world.forget_scene("zaton");

  assert_eq!(
    tell_ready(&mut world, None),
    HashMap::from_iter([(zaton, false)]),
    "still shown"
  );

  let jupiter: RenderSceneId = world
    .show_level(viewport, Some(source(Some("jupiter"))))
    .expect("a scene");

  assert_eq!(
    tell_ready(&mut world, None),
    HashMap::from_iter([(jupiter, false)]),
    "left with its viewport"
  );

  world.show_level(viewport, None);

  assert_eq!(
    tell_ready(&mut world, None),
    HashMap::from_iter([(jupiter, true)]),
    "released"
  );

  world.forget_scene("jupiter");

  assert!(list_drivers(&mut world).is_empty(), "nothing is kept");
}
