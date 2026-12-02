//! How a scene stands its objects by key: the level's spawn once its models are read, or a host's feed, merged only
//! when its revision moves, each object lit before it stands and taken out when unwanted or hidden.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use xrf_math::glam::{Mat4, Vec3};
use xrf_renderer::{
  LevelPart, RenderLevelSpawn, RenderSceneFrame, RenderSceneId, RenderSceneUpdate, RenderSpawnCategory,
  RenderSpawnGroup, RenderSpawnObject, RenderViewportId, RenderWorld, StaticObjectTransform,
};

use crate::contract::world_toggles::WorldToggles;
use crate::host::object::world_fed_object::WorldFedObject;
use crate::host::object::world_fed_transform::WorldFedTransform;
use crate::host::object::world_object_feed::WorldObjectFeed;
use crate::host::object::world_object_key::WorldObjectKey;
use crate::host::object::world_object_mobility::WorldObjectMobility;
use crate::host::object::world_object_read::WorldObjectRead;
use crate::tests::fixtures::{SilentSink, TestLevelSource};
use crate::tests::test_workers::create_workers;
use crate::world::World;

/// Longer than reading a few empty models on the test workers should take.
const WAIT: Duration = Duration::from_secs(10);

/// A prop that is not released nor hidden until detected.
const PROP: RenderSpawnGroup = RenderSpawnGroup {
  category: RenderSpawnCategory::Props,
  is_released: false,
  is_detector_hidden: false,
};

/// What a test's feed answers: nothing before its first revision, then its objects at that revision.
#[derive(Default)]
struct TestFeedState {
  revision: Option<u64>,
  objects: Vec<WorldFedObject>,
}

/// A feed answering whatever the test last set, counting the reads that appended, and the transforms the test asks for
/// once.
#[derive(Default)]
struct TestObjectFeed {
  state: Mutex<TestFeedState>,
  appended: AtomicU32,
  transforms: Mutex<Vec<WorldFedTransform>>,
}

impl TestObjectFeed {
  /// Answers `objects` at `revision` from the next read on.
  fn set(&self, revision: u64, objects: Vec<WorldFedObject>) {
    *self.state.lock().unwrap_or_else(PoisonError::into_inner) = TestFeedState {
      revision: Some(revision),
      objects,
    };
  }

  /// Answers `transforms` at the next frame alone.
  fn update_transforms_once(&self, transforms: Vec<WorldFedTransform>) {
    *self.transforms.lock().unwrap_or_else(PoisonError::into_inner) = transforms;
  }
}

impl WorldObjectFeed for TestObjectFeed {
  fn read(&self, _: Instant, known: Option<u64>, objects: &mut Vec<WorldFedObject>) -> WorldObjectRead {
    let state: MutexGuard<'_, TestFeedState> = self.state.lock().unwrap_or_else(PoisonError::into_inner);

    match state.revision {
      None => WorldObjectRead::Waiting,
      Some(revision) if known == Some(revision) => WorldObjectRead::Unchanged,
      Some(revision) => {
        self.appended.fetch_add(1, Ordering::SeqCst);
        objects.extend(state.objects.iter().cloned());

        WorldObjectRead::Changed { revision }
      }
    }
  }

  fn read_transforms(&self, _: Instant, transforms: &mut Vec<WorldFedTransform>) {
    transforms.append(&mut self.transforms.lock().unwrap_or_else(PoisonError::into_inner));
  }
}

/// Every object transform update the frames posted, in order.
fn list_transform_updates(frames: &[RenderSceneFrame]) -> Vec<StaticObjectTransform> {
  frames
    .iter()
    .flat_map(|frame| &frame.updates)
    .filter_map(|update| match update {
      RenderSceneUpdate::UpdateTransforms(updates) => Some(updates.iter().copied()),
      _ => None,
    })
    .flatten()
    .collect()
}

/// The objects a scene's frames stood and took out, by count.
#[derive(Debug, Default, PartialEq, Eq)]
struct Stood {
  models: usize,
  added: usize,
  removed: usize,
}

impl Stood {
  fn count(frames: &[RenderSceneFrame]) -> Self {
    let mut stood: Self = Self::default();

    for update in frames.iter().flat_map(|frame| &frame.updates) {
      match update {
        RenderSceneUpdate::AddModel { .. } => stood.models += 1,
        RenderSceneUpdate::AddObject { .. } => stood.added += 1,
        RenderSceneUpdate::RemoveObject(_) => stood.removed += 1,
        _ => {}
      }
    }

    stood
  }
}

/// A world showing a level in one viewport.
struct Shown {
  world: World,
  viewport: RenderViewportId,
}

/// A world showing `source` in one viewport.
fn show(source: TestLevelSource) -> Shown {
  let mut world: World = World::new(create_workers());
  let viewport: RenderViewportId = RenderViewportId(1);

  world.attach(viewport, Box::new(SilentSink));
  world.show_level(viewport, Some(Arc::new(source)));

  Shown { world, viewport }
}

/// Advances the world's scenes until a frame says its spawned objects are done, answering every frame to that one.
fn advance_until_done(world: &mut World) -> Vec<RenderSceneFrame> {
  let started: Instant = Instant::now();
  let mut frames: Vec<RenderSceneFrame> = Vec::new();

  while started.elapsed() < WAIT {
    let advanced: HashMap<RenderSceneId, RenderSceneFrame> = world.advance_scenes(Instant::now(), HashMap::new());
    let is_done: bool = advanced
      .values()
      .any(|frame| frame.streaming.done.contains(LevelPart::Spawn));

    frames.extend(advanced.into_values());

    if is_done {
      return frames;
    }

    std::thread::sleep(Duration::from_millis(2));
  }

  panic!("the spawned objects never finished");
}

/// Advances the world's scenes `count` frames, answering them.
fn advance(world: &mut World, count: usize) -> Vec<RenderSceneFrame> {
  (0..count)
    .flat_map(|_| world.advance_scenes(Instant::now(), HashMap::new()).into_values())
    .collect()
}

/// A fed prop of key `key`, picked by the same number, standing as `visual` at `x` metres along.
fn fed(key: u64, visual: &Arc<str>, x: f32) -> WorldFedObject {
  WorldFedObject {
    key: WorldObjectKey::new(key),
    pick: key as u32,
    visual: Arc::clone(visual),
    pose: None,
    transform: Mat4::from_translation(Vec3::new(x, 0.0, 0.0)),
    group: Some(PROP),
    mobility: WorldObjectMobility::Static,
  }
}

#[test]
fn stands_one_visual_posed_by_two_cycles_as_two_models_and_by_one_as_one() {
  let Shown { mut world, viewport } = show(TestLevelSource {
    visuals: vec![String::from("dog")],
    ..TestLevelSource::default()
  });
  let feed: Arc<TestObjectFeed> = Arc::new(TestObjectFeed::default());
  let dog: Arc<str> = Arc::from("dog");
  let stand: Option<Arc<str>> = Some(Arc::from("stand_idle_0"));

  world.set_object_feed(viewport, Arc::clone(&feed) as Arc<dyn WorldObjectFeed>);
  feed.set(
    1,
    vec![
      WorldFedObject {
        pose: stand.clone(),
        ..fed(1, &dog, 0.0)
      },
      WorldFedObject {
        pose: stand,
        ..fed(2, &dog, 2.0)
      },
      fed(3, &dog, 4.0),
    ],
  );

  let stood: Stood = Stood::count(&advance_until_done(&mut world));

  assert_eq!(stood.models, 2, "the dog standing and the dog by its own idle");
  assert_eq!(stood.added, 3);
}

#[test]
fn keeps_a_fed_object_no_group_holds_standing_whatever_groups_are_hidden() {
  let Shown { mut world, viewport } = show(TestLevelSource {
    visuals: vec![String::from("dog")],
    ..TestLevelSource::default()
  });
  let feed: Arc<TestObjectFeed> = Arc::new(TestObjectFeed::default());
  let dog: Arc<str> = Arc::from("dog");

  world.set_toggles(
    viewport,
    WorldToggles {
      is_spawned_props: false,
      is_spawned_items: false,
      is_spawned_weapons: false,
      is_spawned_lamps: false,
      ..WorldToggles::default()
    },
  );
  world.set_object_feed(viewport, Arc::clone(&feed) as Arc<dyn WorldObjectFeed>);
  feed.set(
    1,
    vec![WorldFedObject {
      group: None,
      ..fed(1, &dog, 0.0)
    }],
  );

  assert_eq!(Stood::count(&advance_until_done(&mut world)).added, 1);
}

#[test]
fn stands_the_level_spawn_by_index_once_its_models_are_read() {
  let object = |index: u32, visual: u32| RenderSpawnObject {
    index,
    group: PROP,
    visual,
    transform: Mat4::IDENTITY.to_cols_array(),
  };
  let Shown { mut world, .. } = show(TestLevelSource {
    spawn: Some(RenderLevelSpawn {
      visuals: vec![String::from("box"), String::from("lost")],
      objects: vec![object(0, 0), object(1, 1), object(2, 0)],
      detail: 0.0,
    }),
    visuals: vec![String::from("box")],
    ..TestLevelSource::default()
  });

  assert_eq!(
    Stood::count(&advance_until_done(&mut world)),
    Stood {
      models: 1,
      added: 2,
      removed: 0,
    }
  );
}

#[test]
fn stands_fed_objects_in_place_of_the_spawn_once_the_feed_answers() {
  let Shown { mut world, viewport } = show(TestLevelSource {
    spawn: Some(RenderLevelSpawn {
      visuals: vec![String::from("box")],
      objects: vec![RenderSpawnObject {
        index: 0,
        group: PROP,
        visual: 0,
        transform: Mat4::IDENTITY.to_cols_array(),
      }],
      detail: 0.0,
    }),
    visuals: vec![String::from("box"), String::from("crate")],
    ..TestLevelSource::default()
  });
  let feed: Arc<TestObjectFeed> = Arc::new(TestObjectFeed::default());

  world.set_object_feed(viewport, Arc::clone(&feed) as Arc<dyn WorldObjectFeed>);

  // Waiting holds the spawned objects unloaded.
  for frame in advance(&mut world, 20) {
    assert!(!frame.streaming.done.contains(LevelPart::Spawn));
    assert!(
      frame
        .updates
        .iter()
        .all(|update| !matches!(update, RenderSceneUpdate::AddObject { .. }))
    );
  }

  let crate_visual: Arc<str> = Arc::from("crate");

  feed.set(1, vec![fed(7, &crate_visual, 0.0), fed(9, &crate_visual, 2.0)]);

  assert_eq!(
    Stood::count(&advance_until_done(&mut world)),
    Stood {
      models: 1,
      added: 2,
      removed: 0,
    }
  );
}

#[test]
fn merges_nothing_while_the_feed_revision_holds() {
  let Shown { mut world, viewport } = show(TestLevelSource {
    visuals: vec![String::from("crate")],
    ..TestLevelSource::default()
  });
  let feed: Arc<TestObjectFeed> = Arc::new(TestObjectFeed::default());
  let crate_visual: Arc<str> = Arc::from("crate");

  world.set_object_feed(viewport, Arc::clone(&feed) as Arc<dyn WorldObjectFeed>);
  feed.set(
    1,
    vec![
      fed(1, &crate_visual, 0.0),
      fed(2, &crate_visual, 1.0),
      fed(3, &crate_visual, 2.0),
    ],
  );
  advance_until_done(&mut world);

  // The revision holds: nothing is appended, merged or posted.
  assert_eq!(Stood::count(&advance(&mut world, 30)), Stood::default());
  assert_eq!(feed.appended.load(Ordering::SeqCst), 1);

  // A new revision of the same objects, its visual an equal text in another `Arc`, changes nothing either.
  let same_visual: Arc<str> = Arc::from("crate");

  feed.set(
    2,
    vec![
      fed(1, &same_visual, 0.0),
      fed(2, &same_visual, 1.0),
      fed(3, &same_visual, 2.0),
    ],
  );
  assert_eq!(Stood::count(&advance(&mut world, 10)), Stood::default());

  // One gone, one moved, one new: the gone and the moved leave, the moved and the new stand once lit.
  feed.set(
    3,
    vec![
      fed(1, &crate_visual, 0.0),
      fed(3, &crate_visual, 5.0),
      fed(4, &crate_visual, 6.0),
    ],
  );

  let mut frames: Vec<RenderSceneFrame> = advance(&mut world, 1);

  frames.extend(advance_until_done(&mut world));

  assert_eq!(
    Stood::count(&frames),
    Stood {
      models: 0,
      added: 2,
      removed: 2,
    }
  );
}

/// A movable fed prop, as `fed` makes one.
fn movable(key: u64, visual: &Arc<str>, x: f32) -> WorldFedObject {
  WorldFedObject {
    mobility: WorldObjectMobility::Movable,
    ..fed(key, visual, x)
  }
}

#[test]
fn updates_a_fed_movable_object_s_transform_without_standing_it_again() {
  let Shown { mut world, viewport } = show(TestLevelSource {
    visuals: vec![String::from("crate")],
    ..TestLevelSource::default()
  });
  let feed: Arc<TestObjectFeed> = Arc::new(TestObjectFeed::default());
  let crate_visual: Arc<str> = Arc::from("crate");

  world.set_object_feed(viewport, Arc::clone(&feed) as Arc<dyn WorldObjectFeed>);
  feed.set(1, vec![movable(1, &crate_visual, 0.0), fed(2, &crate_visual, 1.0)]);
  advance_until_done(&mut world);

  // The movable object's transform changes at a new revision: it takes a transform update, nothing taken out or
  // stood.
  feed.set(2, vec![movable(1, &crate_visual, 3.0), fed(2, &crate_visual, 1.0)]);

  let frames: Vec<RenderSceneFrame> = advance(&mut world, 3);
  let updates: Vec<StaticObjectTransform> = list_transform_updates(&frames);

  assert_eq!(Stood::count(&frames), Stood::default());
  assert_eq!(updates.len(), 1, "{updates:?}");
  assert_eq!(updates[0].transform, Mat4::from_translation(Vec3::new(3.0, 0.0, 0.0)));
  assert!(!updates[0].is_teleport);

  // Read between revisions, a movable object takes the transform the feed reads; a static object named there is let
  // be.
  feed.update_transforms_once(vec![
    WorldFedTransform {
      key: WorldObjectKey::new(1),
      transform: Mat4::from_translation(Vec3::new(4.0, 0.0, 0.0)),
      is_teleport: true,
    },
    WorldFedTransform {
      key: WorldObjectKey::new(2),
      transform: Mat4::from_translation(Vec3::new(9.0, 0.0, 0.0)),
      is_teleport: false,
    },
  ]);

  let frames: Vec<RenderSceneFrame> = advance(&mut world, 3);
  let updates: Vec<StaticObjectTransform> = list_transform_updates(&frames);

  assert_eq!(Stood::count(&frames), Stood::default());
  assert_eq!(updates.len(), 1, "the static object stays: {updates:?}");
  assert!(updates[0].is_teleport);
}

#[test]
fn stands_a_fed_object_again_once_when_its_mobility_changes() {
  let Shown { mut world, viewport } = show(TestLevelSource {
    visuals: vec![String::from("crate")],
    ..TestLevelSource::default()
  });
  let feed: Arc<TestObjectFeed> = Arc::new(TestObjectFeed::default());
  let crate_visual: Arc<str> = Arc::from("crate");

  world.set_object_feed(viewport, Arc::clone(&feed) as Arc<dyn WorldObjectFeed>);
  feed.set(1, vec![fed(1, &crate_visual, 0.0)]);
  advance_until_done(&mut world);

  feed.set(2, vec![movable(1, &crate_visual, 0.0)]);

  let mut frames: Vec<RenderSceneFrame> = advance(&mut world, 1);

  frames.extend(advance_until_done(&mut world));
  frames.extend(advance(&mut world, 3));

  assert_eq!(
    Stood::count(&frames),
    Stood {
      models: 0,
      added: 1,
      removed: 1,
    }
  );
  assert!(list_transform_updates(&frames).is_empty());
}

#[test]
fn takes_out_a_fed_object_its_group_hides_and_stands_it_again_when_shown() {
  let Shown { mut world, viewport } = show(TestLevelSource {
    visuals: vec![String::from("crate")],
    ..TestLevelSource::default()
  });
  let feed: Arc<TestObjectFeed> = Arc::new(TestObjectFeed::default());
  let crate_visual: Arc<str> = Arc::from("crate");

  world.set_object_feed(viewport, Arc::clone(&feed) as Arc<dyn WorldObjectFeed>);
  feed.set(1, vec![fed(1, &crate_visual, 0.0)]);
  advance_until_done(&mut world);

  world.set_toggles(
    viewport,
    WorldToggles {
      is_spawned_props: false,
      ..WorldToggles::default()
    },
  );

  assert_eq!(
    Stood::count(&advance(&mut world, 2)),
    Stood {
      models: 0,
      added: 0,
      removed: 1,
    }
  );

  world.set_toggles(viewport, WorldToggles::default());

  assert_eq!(
    Stood::count(&advance(&mut world, 2)),
    Stood {
      models: 0,
      added: 1,
      removed: 0,
    }
  );
}
