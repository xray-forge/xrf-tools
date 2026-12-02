//! Scene object placement by key: the level spawn once its models are read, or a host provider merged only on revision
//! changes, each object lit before placement and removed when unwanted or hidden.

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
use crate::host::object::world_host_object::WorldHostObject;
use crate::host::object::world_host_transform::WorldHostTransform;
use crate::host::object::world_object_key::WorldObjectKey;
use crate::host::object::world_object_mobility::WorldObjectMobility;
use crate::host::object::world_object_provider::WorldObjectProvider;
use crate::host::object::world_object_read::WorldObjectRead;
use crate::tests::fixtures::{SilentSink, TestLevelSource};
use crate::tests::test_workers::create_workers;
use crate::world::World;

/// Upper bound for reading a few empty models on the test workers.
const WAIT: Duration = Duration::from_secs(10);

/// Prop group: not released and not detector-hidden.
const PROP: RenderSpawnGroup = RenderSpawnGroup {
  category: RenderSpawnCategory::Props,
  is_released: false,
  is_detector_hidden: false,
};

/// Test provider state: nothing before the first revision, then its objects at that revision.
#[derive(Default)]
struct TestProviderState {
  revision: Option<u64>,
  objects: Vec<WorldHostObject>,
}

/// Provider returning whatever the test last set, counting appending reads, and returning requested transforms once.
#[derive(Default)]
struct TestObjectProvider {
  state: Mutex<TestProviderState>,
  appended: AtomicU32,
  transforms: Mutex<Vec<WorldHostTransform>>,
}

impl TestObjectProvider {
  /// Returns `objects` at `revision` from the next read.
  fn set(&self, revision: u64, objects: Vec<WorldHostObject>) {
    *self.state.lock().unwrap_or_else(PoisonError::into_inner) = TestProviderState {
      revision: Some(revision),
      objects,
    };
  }

  /// Returns `transforms` on the next frame only.
  fn update_transforms_once(&self, transforms: Vec<WorldHostTransform>) {
    *self.transforms.lock().unwrap_or_else(PoisonError::into_inner) = transforms;
  }
}

impl WorldObjectProvider for TestObjectProvider {
  fn read(&self, _: Instant, known: Option<u64>, objects: &mut Vec<WorldHostObject>) -> WorldObjectRead {
    let state: MutexGuard<'_, TestProviderState> = self.state.lock().unwrap_or_else(PoisonError::into_inner);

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

  fn read_transforms(&self, _: Instant, transforms: &mut Vec<WorldHostTransform>) {
    transforms.append(&mut self.transforms.lock().unwrap_or_else(PoisonError::into_inner));
  }
}

/// Lists every object transform update the frames posted, in order.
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

/// Counts of objects placed and removed by a scene's frames.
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

/// World showing a level in one viewport.
struct Shown {
  world: World,
  viewport: RenderViewportId,
}

/// Creates a world showing `source` in one viewport.
fn show(source: TestLevelSource) -> Shown {
  let mut world: World = World::new(create_workers());
  let viewport: RenderViewportId = RenderViewportId(1);

  world.attach(viewport, Box::new(SilentSink));
  world.show_level(viewport, Some(Arc::new(source)));

  Shown { world, viewport }
}

/// Advances the scenes until a frame reports spawned objects done, returning every frame up to it.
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

/// Advances the scenes `count` frames, returning them.
fn advance(world: &mut World, count: usize) -> Vec<RenderSceneFrame> {
  (0..count)
    .flat_map(|_| world.advance_scenes(Instant::now(), HashMap::new()).into_values())
    .collect()
}

/// Creates hosted prop `key`, picked by the same number, using `visual` at `x` metres.
fn hosted(key: u64, visual: &Arc<str>, x: f32) -> WorldHostObject {
  WorldHostObject {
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
  let provider: Arc<TestObjectProvider> = Arc::new(TestObjectProvider::default());
  let dog: Arc<str> = Arc::from("dog");
  let stand: Option<Arc<str>> = Some(Arc::from("stand_idle_0"));

  world.set_object_provider(viewport, Arc::clone(&provider) as Arc<dyn WorldObjectProvider>);
  provider.set(
    1,
    vec![
      WorldHostObject {
        pose: stand.clone(),
        ..hosted(1, &dog, 0.0)
      },
      WorldHostObject {
        pose: stand,
        ..hosted(2, &dog, 2.0)
      },
      hosted(3, &dog, 4.0),
    ],
  );

  let stood: Stood = Stood::count(&advance_until_done(&mut world));

  assert_eq!(stood.models, 2, "the dog standing and the dog by its own idle");
  assert_eq!(stood.added, 3);
}

#[test]
fn keeps_a_hosted_object_no_group_holds_standing_whatever_groups_are_hidden() {
  let Shown { mut world, viewport } = show(TestLevelSource {
    visuals: vec![String::from("dog")],
    ..TestLevelSource::default()
  });
  let provider: Arc<TestObjectProvider> = Arc::new(TestObjectProvider::default());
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
  world.set_object_provider(viewport, Arc::clone(&provider) as Arc<dyn WorldObjectProvider>);
  provider.set(
    1,
    vec![WorldHostObject {
      group: None,
      ..hosted(1, &dog, 0.0)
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
fn stands_hosted_objects_in_place_of_the_spawn_once_the_provider_answers() {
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
  let provider: Arc<TestObjectProvider> = Arc::new(TestObjectProvider::default());

  world.set_object_provider(viewport, Arc::clone(&provider) as Arc<dyn WorldObjectProvider>);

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

  provider.set(1, vec![hosted(7, &crate_visual, 0.0), hosted(9, &crate_visual, 2.0)]);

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
fn merges_nothing_while_the_provider_revision_holds() {
  let Shown { mut world, viewport } = show(TestLevelSource {
    visuals: vec![String::from("crate")],
    ..TestLevelSource::default()
  });
  let provider: Arc<TestObjectProvider> = Arc::new(TestObjectProvider::default());
  let crate_visual: Arc<str> = Arc::from("crate");

  world.set_object_provider(viewport, Arc::clone(&provider) as Arc<dyn WorldObjectProvider>);
  provider.set(
    1,
    vec![
      hosted(1, &crate_visual, 0.0),
      hosted(2, &crate_visual, 1.0),
      hosted(3, &crate_visual, 2.0),
    ],
  );
  advance_until_done(&mut world);

  // The revision holds: nothing is appended, merged or posted.
  assert_eq!(Stood::count(&advance(&mut world, 30)), Stood::default());
  assert_eq!(provider.appended.load(Ordering::SeqCst), 1);

  // A new revision of the same objects, its visual an equal text in another `Arc`, changes nothing either.
  let same_visual: Arc<str> = Arc::from("crate");

  provider.set(
    2,
    vec![
      hosted(1, &same_visual, 0.0),
      hosted(2, &same_visual, 1.0),
      hosted(3, &same_visual, 2.0),
    ],
  );
  assert_eq!(Stood::count(&advance(&mut world, 10)), Stood::default());

  // One gone, one moved, one new: the gone and the moved leave, the moved and the new stand once lit.
  provider.set(
    3,
    vec![
      hosted(1, &crate_visual, 0.0),
      hosted(3, &crate_visual, 5.0),
      hosted(4, &crate_visual, 6.0),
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

/// Creates a movable hosted prop, as `hosted` does.
fn movable(key: u64, visual: &Arc<str>, x: f32) -> WorldHostObject {
  WorldHostObject {
    mobility: WorldObjectMobility::Movable,
    ..hosted(key, visual, x)
  }
}

#[test]
fn updates_a_hosted_movable_object_s_transform_without_standing_it_again() {
  let Shown { mut world, viewport } = show(TestLevelSource {
    visuals: vec![String::from("crate")],
    ..TestLevelSource::default()
  });
  let provider: Arc<TestObjectProvider> = Arc::new(TestObjectProvider::default());
  let crate_visual: Arc<str> = Arc::from("crate");

  world.set_object_provider(viewport, Arc::clone(&provider) as Arc<dyn WorldObjectProvider>);
  provider.set(1, vec![movable(1, &crate_visual, 0.0), hosted(2, &crate_visual, 1.0)]);
  advance_until_done(&mut world);

  // The movable object's transform changes at a new revision: it takes a transform update, nothing taken out or
  // stood.
  provider.set(2, vec![movable(1, &crate_visual, 3.0), hosted(2, &crate_visual, 1.0)]);

  let frames: Vec<RenderSceneFrame> = advance(&mut world, 3);
  let updates: Vec<StaticObjectTransform> = list_transform_updates(&frames);

  assert_eq!(Stood::count(&frames), Stood::default());
  assert_eq!(updates.len(), 1, "{updates:?}");
  assert_eq!(updates[0].transform, Mat4::from_translation(Vec3::new(3.0, 0.0, 0.0)));
  assert!(!updates[0].is_teleport);

  // Read between revisions, a movable object takes the transform the provider reads; a static object named there is let
  // be.
  provider.update_transforms_once(vec![
    WorldHostTransform {
      key: WorldObjectKey::new(1),
      transform: Mat4::from_translation(Vec3::new(4.0, 0.0, 0.0)),
      is_teleport: true,
    },
    WorldHostTransform {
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
fn stands_a_hosted_object_again_once_when_its_mobility_changes() {
  let Shown { mut world, viewport } = show(TestLevelSource {
    visuals: vec![String::from("crate")],
    ..TestLevelSource::default()
  });
  let provider: Arc<TestObjectProvider> = Arc::new(TestObjectProvider::default());
  let crate_visual: Arc<str> = Arc::from("crate");

  world.set_object_provider(viewport, Arc::clone(&provider) as Arc<dyn WorldObjectProvider>);
  provider.set(1, vec![hosted(1, &crate_visual, 0.0)]);
  advance_until_done(&mut world);

  provider.set(2, vec![movable(1, &crate_visual, 0.0)]);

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
fn takes_out_a_hosted_object_its_group_hides_and_stands_it_again_when_shown() {
  let Shown { mut world, viewport } = show(TestLevelSource {
    visuals: vec![String::from("crate")],
    ..TestLevelSource::default()
  });
  let provider: Arc<TestObjectProvider> = Arc::new(TestObjectProvider::default());
  let crate_visual: Arc<str> = Arc::from("crate");

  world.set_object_provider(viewport, Arc::clone(&provider) as Arc<dyn WorldObjectProvider>);
  provider.set(1, vec![hosted(1, &crate_visual, 0.0)]);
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
