//! Scene object placement by key: the level spawn once its models are read, or a host provider merged only on revision
//! changes, each object lit before placement, a movable one lit again as it moves, and removed when unwanted or hidden.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use xrf_collections::HashMap;
use xrf_geometry::BvhTracer;
use xrf_math::glam::{Mat4, Vec3};
use xrf_renderer_contract::{
  LevelPart, RenderLevelSpawn, RenderModel, RenderModelFailure, RenderSceneFrame, RenderSceneId, RenderSceneUpdate,
  RenderSpawnCategory, RenderSpawnGroup, RenderSpawnObject, RenderViewportId, RenderWorld, StaticModelMobility,
  StaticModelPlace, StaticObjectHemisphere, StaticObjectLighting, StaticObjectTransform,
};
use xrf_renderer_core::ProxyHandle;
use xrf_streaming::LoadWorkers;
use xrf_visual::{BoneVisibility, HemiEstimator};

use crate::contract::world_toggles::WorldToggles;
use crate::host::object::world_host_attachment::WorldHostAttachment;
use crate::host::object::world_host_object::WorldHostObject;
use crate::host::object::world_host_transform::WorldHostTransform;
use crate::host::object::world_object_frame::WorldObjectFrame;
use crate::host::object::world_object_key::WorldObjectKey;
use crate::host::object::world_object_mobility::WorldObjectMobility;
use crate::host::object::world_object_model::WorldObjectModel;
use crate::host::object::world_object_provider::WorldObjectProvider;
use crate::host::object::world_object_read::WorldObjectRead;
use crate::host::world_level_source::WorldLevelSource;
use crate::level::animation::level_animation::LevelAnimation;
use crate::level::streaming::hidden_spawn_groups::HiddenSpawnGroups;
use crate::level::streaming::objects::level_objects::LevelObjects;
use crate::level::streaming::objects::lighting::object_lighting::ObjectLighting;
use crate::level::streaming::objects::wanted_object::WantedObject;
use crate::level::streaming::spawn_filter::SpawnFilter;
use crate::tests::fixtures::{SilentSink, TestLevelReads, TestLevelSource};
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
  fn read(&self, _: Instant, known: Option<u64>, frame: &mut WorldObjectFrame) -> WorldObjectRead {
    let state: MutexGuard<'_, TestProviderState> = self.state.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(revision) = state.revision else {
      return WorldObjectRead::Waiting;
    };

    frame
      .transforms
      .append(&mut self.transforms.lock().unwrap_or_else(PoisonError::into_inner));

    if known == Some(revision) {
      return WorldObjectRead::Unchanged;
    }

    self.appended.fetch_add(1, Ordering::SeqCst);
    frame.objects.extend(state.objects.iter().cloned());

    WorldObjectRead::Changed { revision }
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

/// `object` standing in the first frame of cycle `pose`.
fn posed(mut object: WorldHostObject, pose: Option<Arc<str>>) -> WorldHostObject {
  object.model.pose = pose;
  object
}

/// Creates hosted prop `key`, picked by the same number, using `visual` at `x` metres.
fn hosted(key: u64, visual: &Arc<str>, x: f32) -> WorldHostObject {
  WorldHostObject {
    key: WorldObjectKey::new(key),
    pick: key as u32,
    model: WorldObjectModel {
      visual: Arc::clone(visual),
      pose: None,
      is_animated: false,
    },
    transform: Mat4::from_translation(Vec3::new(x, 0.0, 0.0)),
    group: Some(PROP),
    mobility: WorldObjectMobility::Static,
    attachment: None,
    bone_visibility: Vec::new(),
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
      posed(hosted(1, &dog, 0.0), stand.clone()),
      posed(hosted(2, &dog, 2.0), stand),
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

/// Posts the models of a 40-model spawn with the viewport `is_covered`, frames 50 ms apart so the models are read
/// between them, until every one is posted; answers the most one frame posted and whether every frame said it was
/// covered as asked.
fn post_spawn_models(is_covered: bool) -> (usize, bool) {
  let names: Vec<String> = (0..40).map(|index| format!("box{index}")).collect();
  let Shown { mut world, viewport } = show(TestLevelSource {
    spawn: Some(RenderLevelSpawn {
      visuals: names.clone(),
      objects: (0..40)
        .map(|index| RenderSpawnObject {
          index,
          group: PROP,
          visual: index,
          transform: Mat4::IDENTITY.to_cols_array(),
        })
        .collect(),
      detail: 0.0,
    }),
    visuals: names,
    ..TestLevelSource::default()
  });
  let started: Instant = Instant::now();
  let (mut most, mut posted, mut is_said): (usize, usize, bool) = (0, 0, true);

  world.set_covered(viewport, is_covered);

  while posted < 40 && started.elapsed() < WAIT {
    for frame in world.advance_scenes(Instant::now(), HashMap::new()).into_values() {
      let models: usize = Stood::count(std::slice::from_ref(&frame)).models;

      most = most.max(models);
      posted += models;
      is_said &= frame.is_covered == is_covered;
    }

    std::thread::sleep(Duration::from_millis(50));
  }

  assert_eq!(posted, 40, "every model posted");

  (most, is_said)
}

// A loading view covering the picture lets a frame post more models, since the scene's cost of taking them in shows
// nowhere; the scene is told, to pace its own intake the same way.
#[test]
fn posts_more_models_a_frame_while_the_viewport_is_covered() {
  let (uncovered, is_uncovered_said): (usize, bool) = post_spawn_models(false);
  let (covered, is_covered_said): (usize, bool) = post_spawn_models(true);

  assert_eq!(uncovered, 16, "a few a frame in play");
  assert!(covered > 16, "{covered} a frame under the cover");
  assert!(
    is_uncovered_said && is_covered_said,
    "each frame says whether it is covered"
  );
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
fn lights_the_level_spawn_by_the_source_s_fallback_where_it_has_no_estimator() {
  let Shown { mut world, .. } = show(TestLevelSource {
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
    visuals: vec![String::from("box")],
    fallback: Some(StaticObjectHemisphere::OPEN),
    ..TestLevelSource::default()
  });
  let lit: Vec<Option<StaticObjectHemisphere>> = advance_until_done(&mut world)
    .iter()
    .flat_map(|frame| &frame.updates)
    .filter_map(|update| match update {
      RenderSceneUpdate::AddObject { place, .. } => Some(place.lighting),
      _ => None,
    })
    .collect();

  assert_eq!(lit, [Some(StaticObjectHemisphere::OPEN)]);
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
pub(super) fn movable(key: u64, visual: &Arc<str>, x: f32) -> WorldHostObject {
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

// The bones a host shows are posed on the object as it stands, so a change to them stands it again.
#[test]
fn stands_a_hosted_object_again_once_when_its_bone_visibility_changes() {
  let Shown { mut world, viewport } = show(TestLevelSource {
    visuals: vec![String::from("crate")],
    ..TestLevelSource::default()
  });
  let provider: Arc<TestObjectProvider> = Arc::new(TestObjectProvider::default());
  let crate_visual: Arc<str> = Arc::from("crate");

  world.set_object_provider(viewport, Arc::clone(&provider) as Arc<dyn WorldObjectProvider>);
  provider.set(1, vec![hosted(1, &crate_visual, 0.0)]);
  advance_until_done(&mut world);

  provider.set(
    2,
    vec![WorldHostObject {
      bone_visibility: vec![BoneVisibility {
        bone: Arc::from("lid"),
        is_visible: false,
      }],
      ..hosted(1, &crate_visual, 0.0)
    }],
  );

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
}

/// Creates a first-person hosted object no group holds, as `hosted` does, hanging from a bone of `parent` when given.
pub(super) fn first_person(key: u64, visual: &Arc<str>, parent: Option<u64>) -> WorldHostObject {
  WorldHostObject {
    group: None,
    mobility: WorldObjectMobility::FirstPerson,
    attachment: parent.map(|parent| WorldHostAttachment {
      parent: WorldObjectKey::new(parent),
      bone: Arc::from("lead_gun"),
      is_root_locked: true,
    }),
    ..hosted(key, visual, 0.0)
  }
}

// First-person objects stand lit by no estimate; one hanging from another's bone waits for its parent, keyed after it
// here, and the transform its provider reads for it is the offset from that bone, which no update posts.
#[test]
fn stands_first_person_objects_unestimated_and_leaves_an_attached_one_to_its_parent() {
  let Shown { mut world, viewport } = show(TestLevelSource {
    visuals: vec![String::from("hands")],
    ..TestLevelSource::default()
  });
  let provider: Arc<TestObjectProvider> = Arc::new(TestObjectProvider::default());
  let hands: Arc<str> = Arc::from("hands");

  world.set_object_provider(viewport, Arc::clone(&provider) as Arc<dyn WorldObjectProvider>);
  provider.set(1, vec![first_person(1, &hands, Some(2)), first_person(2, &hands, None)]);

  let mut frames: Vec<RenderSceneFrame> = advance_until_done(&mut world);

  frames.extend(advance(&mut world, 2));

  let places: Vec<StaticModelPlace> = frames
    .iter()
    .flat_map(|frame| &frame.updates)
    .filter_map(|update| match update {
      RenderSceneUpdate::AddObject { place, .. } => Some(*place),
      _ => None,
    })
    .collect();

  assert_eq!(places.iter().map(|place| place.object).collect::<Vec<u32>>(), [2, 1]);
  assert!(
    places
      .iter()
      .all(|place| place.mobility == StaticModelMobility::FirstPerson && place.lighting.is_none()),
    "{places:?}"
  );

  provider.update_transforms_once(vec![
    WorldHostTransform {
      key: WorldObjectKey::new(1),
      transform: Mat4::from_translation(Vec3::new(2.0, 0.0, 0.0)),
      is_teleport: false,
    },
    WorldHostTransform {
      key: WorldObjectKey::new(2),
      transform: Mat4::from_translation(Vec3::new(1.0, 0.0, 0.0)),
      is_teleport: false,
    },
  ]);

  let updates: Vec<StaticObjectTransform> = list_transform_updates(&advance(&mut world, 3));

  assert_eq!(updates.len(), 1, "{updates:?}");
  assert_eq!(updates[0].transform, Mat4::from_translation(Vec3::new(1.0, 0.0, 0.0)));
}

/// One object's lighting, as a place holds it.
type Lighting = Option<StaticObjectHemisphere>;

/// Hosted objects streamed from `LevelObjects` alone, each frame a chosen step after the last.
pub(super) struct Streamed {
  pub objects: LevelObjects,
  pub animation: LevelAnimation,
  provider: Arc<TestObjectProvider>,
}

impl Streamed {
  /// Streams `hosted` over a level whose sky a roof three metres up covers beyond five metres along `x`.
  pub(super) fn start(hosted: Vec<WorldHostObject>) -> Self {
    let streamed: Self = Self::open(true);

    streamed.provider.set(1, hosted);
    streamed
  }

  /// Opens that level, its host listing nothing yet, shown when `is_shown`.
  fn open(is_shown: bool) -> Self {
    let workers: LoadWorkers = create_workers();
    let corners: [Vec3; 4] = [
      Vec3::new(5.0, 3.0, -500.0),
      Vec3::new(500.0, 3.0, -500.0),
      Vec3::new(500.0, 3.0, 500.0),
      Vec3::new(5.0, 3.0, 500.0),
    ];
    // Wound both ways, so it blocks from either side.
    let roof: BvhTracer = BvhTracer::new(&corners, &[[0, 1, 2], [0, 2, 3], [2, 1, 0], [3, 2, 0]]);
    let source: Arc<dyn WorldLevelSource> = Arc::new(TestLevelSource {
      visuals: vec![String::from("crate")],
      hemi: Some(Arc::new(HemiEstimator::new(Arc::new(roof), &[]))),
      ..TestLevelSource::default()
    });
    let mut objects: LevelObjects = LevelObjects::start(source, &workers);
    let mut animation: LevelAnimation = LevelAnimation::new(&workers);
    let provider: Arc<TestObjectProvider> = Arc::new(TestObjectProvider::default());

    objects.set_provider(
      &mut Vec::new(),
      &mut animation,
      Arc::clone(&provider) as Arc<dyn WorldObjectProvider>,
    );
    objects.set_shown(is_shown);

    Self {
      objects,
      animation,
      provider,
    }
  }

  /// Streams one frame `step` after the last, returning its updates.
  fn stream(&mut self, step: Duration) -> Vec<RenderSceneUpdate> {
    self.stream_at(Instant::now(), step)
  }

  /// Streams one frame at `now`, `step` after the last, returning its updates.
  fn stream_at(&mut self, now: Instant, step: Duration) -> Vec<RenderSceneUpdate> {
    let mut updates: Vec<RenderSceneUpdate> = Vec::new();
    let hidden: SpawnFilter<'_> = SpawnFilter {
      groups: HiddenSpawnGroups::default(),
      objects: &[],
    };

    self
      .objects
      .stream(&mut updates, &mut self.animation, now, step, hidden);

    updates
  }

  /// Streams frames with no time between them until `until` holds, returning their updates.
  pub(super) fn stream_until(&mut self, until: impl Fn(&Self) -> bool) -> Vec<RenderSceneUpdate> {
    let started: Instant = Instant::now();
    let mut updates: Vec<RenderSceneUpdate> = Vec::new();

    while started.elapsed() < WAIT {
      updates.extend(self.stream(Duration::ZERO));

      if until(self) {
        return updates;
      }

      std::thread::sleep(Duration::from_millis(2));
    }

    panic!("the objects never came to what the test waits for");
  }

  /// Returns the object at `key`.
  pub(super) fn find(&self, key: u64) -> &WantedObject {
    self
      .objects
      .find_object(WorldObjectKey::new(key))
      .expect("the object wanted")
  }

  /// Returns whether the object at `key` stands with its lighting settled.
  fn is_settled(&self, key: u64) -> bool {
    let object: &WantedObject = self.find(key);

    object.standing.is_some() && object.lighting == ObjectLighting::Settled
  }

  /// Moves the object at `key` to `x` metres along `x` on the next frame.
  fn move_to(&self, key: u64, x: f32) {
    self.provider.update_transforms_once(vec![WorldHostTransform {
      key: WorldObjectKey::new(key),
      transform: Mat4::from_translation(Vec3::new(x, 0.0, 0.0)),
      is_teleport: false,
    }]);
  }
}

/// Lists every lighting update the updates hold, in order.
fn list_lighting_updates(updates: &[RenderSceneUpdate]) -> Vec<StaticObjectLighting> {
  updates
    .iter()
    .filter_map(|update| match update {
      RenderSceneUpdate::UpdateLighting(updates) => Some(updates.iter().copied()),
      _ => None,
    })
    .flatten()
    .collect()
}

#[test]
fn estimates_a_movable_object_s_lighting_again_once_a_metre_away_one_request_at_a_time() {
  let crate_visual: Arc<str> = Arc::from("crate");
  let mut streamed: Streamed = Streamed::start(vec![movable(1, &crate_visual, -30.0), hosted(2, &crate_visual, -40.0)]);

  streamed.stream_until(|streamed| streamed.is_settled(1) && streamed.is_settled(2));

  assert_eq!(streamed.objects.count_estimate_requests(), 2, "a first estimate each");

  streamed.move_to(1, -29.5);
  streamed.stream(Duration::ZERO);

  assert_eq!(
    streamed.objects.count_estimate_requests(),
    2,
    "under a metre asks nothing"
  );

  streamed.move_to(1, -29.0);
  streamed.stream(Duration::ZERO);

  assert_eq!(streamed.objects.count_estimate_requests(), 3, "a metre asks once");
  assert!(matches!(streamed.find(1).lighting, ObjectLighting::Updating(_)));

  // The answer is taken after the frame's moves: the next frame's move still finds the request in flight.
  streamed.move_to(1, -26.0);
  streamed.stream(Duration::ZERO);

  assert_eq!(
    streamed.objects.count_estimate_requests(),
    3,
    "one request in flight at a time"
  );

  streamed.move_to(2, 20.0);
  streamed.stream_until(|streamed| streamed.is_settled(1));

  assert_eq!(
    streamed.objects.count_estimate_requests(),
    3,
    "a static object is never estimated again"
  );
  assert_eq!(
    streamed.find(1).estimated_at,
    Vec3::new(-29.0, 0.0, 0.0),
    "where it was asked"
  );
}

#[test]
fn draws_a_first_estimate_whole_and_blends_toward_a_later_one_by_x_ray_s_rule() {
  let crate_visual: Arc<str> = Arc::from("crate");
  let mut streamed: Streamed = Streamed::start(vec![movable(1, &crate_visual, -30.0)]);
  let stood: Vec<RenderSceneUpdate> = streamed.stream_until(|streamed| streamed.is_settled(1));
  let open: Lighting = streamed.find(1).estimate;

  assert!(open.is_some());
  assert!(
    stood
      .iter()
      .any(|update| matches!(update, RenderSceneUpdate::AddObject { place, .. } if place.lighting == open)),
    "it stands lit by its first estimate whole"
  );

  // Under the roof, the request answered: nothing posted until time passes.
  streamed.move_to(1, 20.0);

  let answered: Vec<RenderSceneUpdate> =
    streamed.stream_until(|streamed| streamed.find(1).lighting == ObjectLighting::Settled);
  let (sheltered, drawn): (Lighting, Lighting) = (streamed.find(1).estimate, streamed.find(1).place.lighting);

  assert!(list_lighting_updates(&answered).is_empty());
  assert_eq!(drawn, open);
  assert!(
    sheltered.is_some_and(|lighting| lighting.sky < open.unwrap().sky),
    "the roof hides some of the sky: {sheltered:?} under, {open:?} open"
  );

  // Each tenth of a second moves a tenth of the way, until within half a byte it lands.
  let step: Duration = Duration::from_millis(100);
  let share: f32 = 0.1;
  let (target, mut expected): (StaticObjectHemisphere, StaticObjectHemisphere) = (sheltered.unwrap(), open.unwrap());
  let mut frames: usize = 0;

  loop {
    let lit: Vec<StaticObjectLighting> = list_lighting_updates(&streamed.stream(step));

    if lit.is_empty() {
      break;
    }

    frames += 1;
    expected = StaticObjectHemisphere {
      cube: std::array::from_fn(|face| expected.cube[face] + (target.cube[face] - expected.cube[face]) * share),
      sky: expected.sky + (target.sky - expected.sky) * share,
    };

    let drawn: StaticObjectHemisphere = lit[0].lighting.unwrap();

    assert_eq!(lit.len(), 1);
    assert!(frames < 100, "it settles");

    if drawn == target {
      let is_near: bool = (expected.sky - target.sky).abs() < 0.5 / 255.0
        && (0..6).all(|face| (expected.cube[face] - target.cube[face]).abs() < 0.5 / 255.0);

      assert!(is_near, "it lands only within half a byte: {expected:?}");

      expected = target;
    } else {
      assert!((drawn.sky - expected.sky).abs() < 1e-6, "{drawn:?} for {expected:?}");
      assert!((0..6).all(|face| (drawn.cube[face] - expected.cube[face]).abs() < 1e-6));
    }
  }

  assert!(frames > 2, "it blends over frames: {frames}");
  assert_eq!(streamed.find(1).place.lighting, sheltered, "landed on the estimate");
  assert!(
    list_lighting_updates(&streamed.stream(step)).is_empty(),
    "settled lighting posts nothing"
  );
}

#[test]
fn forgets_the_lighting_request_of_an_object_removed_while_it_runs() {
  let crate_visual: Arc<str> = Arc::from("crate");
  let mut streamed: Streamed = Streamed::start(vec![movable(1, &crate_visual, -30.0)]);

  streamed.stream_until(|streamed| streamed.is_settled(1));
  streamed.move_to(1, 20.0);
  streamed.stream(Duration::ZERO);
  streamed.provider.set(2, Vec::new());

  let mut updates: Vec<RenderSceneUpdate> = Vec::new();

  for _ in 0..50 {
    updates.extend(streamed.stream(Duration::from_millis(100)));
    std::thread::sleep(Duration::from_millis(2));
  }

  assert!(list_lighting_updates(&updates).is_empty());
  assert_eq!(
    updates
      .iter()
      .filter(|update| matches!(update, RenderSceneUpdate::RemoveObject(_)))
      .count(),
    1
  );
  assert!(streamed.objects.find_object(WorldObjectKey::new(1)).is_none());
}

// An object its host changes while its lighting is estimated stands again under its key: it takes the lighting of where
// it stands now, not the answer still on its way for where it stood.
#[test]
fn lights_an_object_placed_again_where_it_stands_now() {
  let crate_visual: Arc<str> = Arc::from("crate");
  let mut covered: Streamed = Streamed::start(vec![movable(1, &crate_visual, 20.0)]);

  covered.stream_until(|streamed| streamed.is_settled(1));

  let mut streamed: Streamed = Streamed::start(vec![movable(1, &crate_visual, -30.0)]);

  streamed.stream_until(|streamed| matches!(streamed.find(1).lighting, ObjectLighting::Estimating(_)));
  streamed.provider.set(
    2,
    vec![WorldHostObject {
      pick: 2,
      ..movable(1, &crate_visual, 20.0)
    }],
  );
  streamed.stream_until(|streamed| streamed.is_settled(1));

  assert_eq!(streamed.find(1).place.object, 2);
  assert_eq!(streamed.find(1).estimate, covered.find(1).estimate);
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

// A scene no viewport shows reads nothing from its host, its objects standing as they were; a new host's first frame
// keeps the models of the objects it lists again and lets the rest go.
#[test]
fn stands_its_host_objects_still_unshown_and_keeps_them_across_a_new_host() {
  let crate_visual: Arc<str> = Arc::from("crate");
  let mut streamed: Streamed = Streamed::start(vec![hosted(1, &crate_visual, -30.0), hosted(2, &crate_visual, -40.0)]);

  streamed.stream_until(|streamed| streamed.is_settled(1) && streamed.is_settled(2));
  streamed.objects.set_shown(false);
  streamed.provider.set(2, Vec::new());
  streamed.stream(Duration::ZERO);

  assert!(streamed.find(2).standing.is_some(), "unshown, its host is not read");
  assert!(streamed.objects.is_done(), "unshown, its host owes nothing");

  let next: Arc<TestObjectProvider> = Arc::new(TestObjectProvider::default());

  next.set(1, vec![hosted(1, &crate_visual, -30.0)]);
  streamed.objects.set_provider(
    &mut Vec::new(),
    &mut streamed.animation,
    Arc::clone(&next) as Arc<dyn WorldObjectProvider>,
  );
  streamed.objects.set_shown(true);

  assert!(!streamed.objects.is_done(), "shown, it waits for its new host's answer");

  streamed.stream(Duration::ZERO);

  assert!(streamed.find(1).standing.is_some(), "listed again, it stands on");
  assert!(
    streamed.objects.find_object(WorldObjectKey::new(2)).is_none(),
    "not listed, it goes"
  );
}

/// The model a still crate stands as.
fn crate_model() -> WorldObjectModel {
  WorldObjectModel {
    visual: Arc::from("crate"),
    pose: None,
    is_animated: false,
  }
}

// A scene kept loaded unshown reads the models it is given ahead of its host, placing nothing, and stands ready once
// they are in; the host's objects shown later stand on them without a read.
#[test]
fn reads_models_given_ahead_unshown_so_its_hosts_objects_stand_on_them() {
  let crate_visual: Arc<str> = Arc::from("crate");
  let mut streamed: Streamed = Streamed::open(false);

  streamed.objects.preload_models(&[crate_model()]);
  streamed.stream_until(|streamed| streamed.objects.is_done());

  assert_eq!(streamed.objects.count_models(), (1, 1), "the model given, read");
  assert!(
    streamed.objects.find_object(WorldObjectKey::new(1)).is_none(),
    "nothing placed"
  );

  streamed.objects.set_shown(true);
  streamed.provider.set(1, vec![hosted(1, &crate_visual, -30.0)]);
  streamed.stream_until(|streamed| streamed.is_settled(1));

  assert_eq!(streamed.objects.count_models(), (1, 1), "no model read again");
}

/// Counts the models `updates` take out of the scene.
fn count_removed_models(updates: &[RenderSceneUpdate]) -> usize {
  updates
    .iter()
    .filter(|update| matches!(update, RenderSceneUpdate::RemoveModel(_)))
    .count()
}

// A shown scene keeps a model its objects all left for a grace, so one coming back finds it, then takes it out.
#[test]
fn lets_a_model_no_object_stands_as_go_after_a_grace() {
  let crate_visual: Arc<str> = Arc::from("crate");
  let mut streamed: Streamed = Streamed::start(vec![hosted(1, &crate_visual, -30.0)]);

  streamed.stream_until(|streamed| streamed.is_settled(1));
  streamed.provider.set(2, Vec::new());

  let left: Instant = Instant::now();

  assert_eq!(count_removed_models(&streamed.stream_at(left, Duration::ZERO)), 0);
  assert_eq!(
    count_removed_models(&streamed.stream_at(left + Duration::from_secs(29), Duration::ZERO)),
    0,
    "kept within the grace"
  );
  assert_eq!(
    count_removed_models(&streamed.stream_at(left + Duration::from_secs(30), Duration::ZERO)),
    1,
    "taken out after it"
  );
}

// A shown scene keeps at most its cap of unused models within their grace, the oldest past it leaving at once, a few a
// frame.
#[test]
fn lets_the_oldest_unused_models_past_the_cap_go_a_few_a_frame() {
  let mut streamed: Streamed = Streamed::open(false);
  let models: Vec<WorldObjectModel> = (0..LevelObjects::MOST_UNUSED_MODELS + 40)
    .map(|index| WorldObjectModel {
      pose: Some(Arc::from(format!("pose_{index}"))),
      ..crate_model()
    })
    .collect();

  streamed.objects.preload_models(&models);
  streamed.stream_until(|streamed| streamed.objects.is_done());
  streamed.objects.set_shown(true);

  let now: Instant = Instant::now();
  let removed: Vec<usize> = (0..5)
    .map(|_| count_removed_models(&streamed.stream_at(now, Duration::ZERO)))
    .collect();

  assert_eq!(
    removed,
    [
      LevelObjects::UNUSED_MODELS_PER_FRAME,
      LevelObjects::UNUSED_MODELS_PER_FRAME,
      8,
      0,
      0
    ]
  );
  assert_eq!(
    count_removed_models(&streamed.stream_at(now + LevelObjects::UNUSED_MODEL_GRACE, Duration::ZERO)),
    LevelObjects::UNUSED_MODELS_PER_FRAME,
    "the rest leave after their grace"
  );
}

// A model read ahead again while no object stands as it waits a whole grace more for the host that asked.
#[test]
fn keeps_an_unused_model_read_ahead_again_for_another_grace() {
  let mut streamed: Streamed = Streamed::open(false);

  streamed.objects.preload_models(&[crate_model()]);
  streamed.stream_until(|streamed| streamed.objects.is_done());
  streamed.objects.set_shown(true);

  let read: Instant = Instant::now();
  let again: Instant = read + Duration::from_secs(20);

  streamed.stream_at(read, Duration::ZERO);
  streamed.objects.preload_models(&[crate_model()]);
  streamed.stream_at(again, Duration::ZERO);

  assert_eq!(
    count_removed_models(&streamed.stream_at(read + LevelObjects::UNUSED_MODEL_GRACE, Duration::ZERO)),
    0,
    "kept past the first grace"
  );
  assert_eq!(
    count_removed_models(&streamed.stream_at(again + LevelObjects::UNUSED_MODEL_GRACE, Duration::ZERO)),
    1,
    "taken out after the second"
  );
}

// A model the scene refuses before any object stands as it stays refused past its grace, so an object naming it later
// neither reads it again nor has it refused again.
#[test]
fn reads_no_refused_model_again_once_its_grace_is_over() {
  let crate_visual: Arc<str> = Arc::from("crate");
  let mut streamed: Streamed = Streamed::open(false);

  streamed.objects.preload_models(&[crate_model()]);

  let handle: ProxyHandle<RenderModel> = streamed
    .stream_until(|streamed| streamed.objects.is_done())
    .iter()
    .find_map(|update| match update {
      RenderSceneUpdate::AddModel { handle, .. } => Some(*handle),
      _ => None,
    })
    .expect("the model posted");
  let read: Instant = Instant::now();

  streamed.objects.set_shown(true);
  streamed.stream_at(read, Duration::ZERO);
  streamed.objects.forget_failed_models(
    &mut streamed.animation,
    vec![RenderModelFailure {
      handle,
      reason: String::from("no room"),
    }],
  );

  let past: Instant = read + LevelObjects::UNUSED_MODEL_GRACE;

  assert_eq!(count_removed_models(&streamed.stream_at(past, Duration::ZERO)), 0);

  streamed.provider.set(1, vec![hosted(1, &crate_visual, -30.0)]);
  streamed.stream_at(past, Duration::ZERO);

  assert_eq!(streamed.objects.count_models(), (1, 1), "no model read again");
  assert_eq!(streamed.objects.list_failures().len(), 1);
}

// An unshown scene keeps every model, the ones read ahead of any object above all.
#[test]
fn keeps_models_read_ahead_while_unshown() {
  let mut streamed: Streamed = Streamed::open(false);

  streamed.objects.preload_models(&[crate_model()]);
  streamed.stream_until(|streamed| streamed.objects.is_done());

  assert_eq!(
    count_removed_models(&streamed.stream_at(Instant::now() + Duration::from_secs(600), Duration::ZERO)),
    0
  );
}

// A host providing the objects before the scene's first frame spares the level's spawn its read.
#[test]
fn reads_no_spawn_where_a_host_provides_the_objects_from_the_first_frame() {
  let workers: LoadWorkers = create_workers();
  let source: TestLevelSource = TestLevelSource::default();
  let reads: Arc<TestLevelReads> = Arc::clone(&source.reads);
  let mut objects: LevelObjects = LevelObjects::start(Arc::new(source), &workers);
  let mut animation: LevelAnimation = LevelAnimation::new(&workers);
  let hidden: SpawnFilter<'_> = SpawnFilter {
    groups: HiddenSpawnGroups::default(),
    objects: &[],
  };

  objects.set_provider(
    &mut Vec::new(),
    &mut animation,
    Arc::new(TestObjectProvider::default()) as Arc<dyn WorldObjectProvider>,
  );
  objects.set_shown(true);
  objects.stream(&mut Vec::new(), &mut animation, Instant::now(), Duration::ZERO, hidden);

  assert_eq!(reads.spawn.load(Ordering::SeqCst), 0);
}
