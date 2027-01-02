//! Placement, lighting and removal of scene objects by key, from the level's spawn or a host's provider.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use xrf_collections::HashMap;
use xrf_engine_target::XrayEngine;
use xrf_geometry::BvhTracer;
use xrf_math::glam::{Mat4, Vec3};
use xrf_renderer_contract::{
  CameraFrame, RenderContentKind, RenderModel, RenderModelFailure, RenderObject, RenderSceneFeedback, RenderSceneFrame,
  RenderSceneId, RenderSceneUpdate, RenderViewportId, RenderWorld, StaticModelMobility, StaticModelPlace,
  StaticObjectLighting, StaticObjectSkyVisibility, StaticObjectTransform,
};
use xrf_renderer_core::ProxyHandle;
use xrf_streaming::LoadWorkers;
use xrf_visual::{BoneVisibility, HemiEstimator};

use crate::contract::world_toggles::WorldToggles;
use crate::host::object::world_host_attachment::WorldHostAttachment;
use crate::host::object::world_host_launch::WorldHostLaunch;
use crate::host::object::world_host_object::WorldHostObject;
use crate::host::object::world_host_object_light::WorldHostObjectLight;
use crate::host::object::world_host_socket::WorldHostSocket;
use crate::host::object::world_host_transform::WorldHostTransform;
use crate::host::object::world_object_frame::WorldObjectFrame;
use crate::host::object::world_object_key::WorldObjectKey;
use crate::host::object::world_object_mobility::WorldObjectMobility;
use crate::host::object::world_object_model::WorldObjectModel;
use crate::host::object::world_object_provider::WorldObjectProvider;
use crate::host::object::world_object_read::WorldObjectRead;
use crate::host::spawn::world_level_spawn::WorldLevelSpawn;
use crate::host::spawn::world_spawn_category::WorldSpawnCategory;
use crate::host::spawn::world_spawn_group::WorldSpawnGroup;
use crate::host::spawn::world_spawn_object::WorldSpawnObject;
use crate::host::world_scene_source::WorldSceneSource;
use crate::level::animation::level_animation::LevelAnimation;
use crate::level::lights::level_lights::LevelLights;
use crate::level::streaming::hidden_spawn_groups::HiddenSpawnGroups;
use crate::level::streaming::objects::level_objects::LevelObjects;
use crate::level::streaming::objects::lighting::object_lighting::ObjectLighting;
use crate::level::streaming::objects::models::object_models::ObjectModels;
use crate::level::streaming::objects::wanted_object::WantedObject;
use crate::level::streaming::spawn_filter::SpawnFilter;
use crate::level::streaming::streaming_context::StreamingContext;
use crate::tests::fixtures::{SilentSink, TestLevelReads, TestLevelSource};
use crate::tests::level::object_lights::{hosted as hosted_light, light};
use crate::tests::test_workers::create_workers;
use crate::world::World;

const WAIT: Duration = Duration::from_secs(10);

const PROP: WorldSpawnGroup = WorldSpawnGroup {
  category: WorldSpawnCategory::Props,
  is_released: false,
  is_detector_hidden: false,
};

#[derive(Default)]
struct TestProviderState {
  revision: Option<u64>,
  objects: Vec<WorldHostObject>,
  lights: Vec<WorldHostObjectLight>,
  resident_models: Vec<WorldObjectModel>,
}

#[derive(Default)]
struct TestObjectProvider {
  state: Mutex<TestProviderState>,
  appended: AtomicU32,
  transforms: Mutex<Vec<WorldHostTransform>>,
  launches: Mutex<Vec<WorldHostLaunch>>,
}

impl TestObjectProvider {
  fn set(&self, revision: u64, objects: Vec<WorldHostObject>) {
    self.set_lit(revision, objects, Vec::new());
  }

  fn set_lit(&self, revision: u64, objects: Vec<WorldHostObject>, lights: Vec<WorldHostObjectLight>) {
    *self.state.lock().unwrap_or_else(PoisonError::into_inner) = TestProviderState {
      revision: Some(revision),
      objects,
      lights,
      resident_models: Vec::new(),
    };
  }

  fn set_resident(&self, revision: u64, resident_models: Vec<WorldObjectModel>) {
    *self.state.lock().unwrap_or_else(PoisonError::into_inner) = TestProviderState {
      revision: Some(revision),
      resident_models,
      ..TestProviderState::default()
    };
  }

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
    frame
      .launches
      .append(&mut self.launches.lock().unwrap_or_else(PoisonError::into_inner));

    if known == Some(revision) {
      return WorldObjectRead::Unchanged;
    }

    self.appended.fetch_add(1, Ordering::SeqCst);
    frame.objects.extend(state.objects.iter().cloned());
    frame.object_lights.extend(state.lights.iter().cloned());
    frame.resident_models.extend(state.resident_models.iter().cloned());

    WorldObjectRead::Changed { revision }
  }
}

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

struct Shown {
  world: World,
  viewport: RenderViewportId,
}

fn show(source: TestLevelSource) -> Shown {
  let mut world: World = World::new(create_workers());
  let viewport: RenderViewportId = RenderViewportId(1);

  world.attach(viewport, Box::new(SilentSink));
  world.show_level(viewport, Some(Arc::new(source)));

  Shown { world, viewport }
}

fn advance_until_done(world: &mut World) -> Vec<RenderSceneFrame> {
  let started: Instant = Instant::now();
  let mut frames: Vec<RenderSceneFrame> = Vec::new();

  while started.elapsed() < WAIT {
    let advanced: HashMap<RenderSceneId, RenderSceneFrame> = world.advance_scenes(Instant::now(), HashMap::new());
    let is_done: bool = advanced
      .values()
      .any(|frame| !frame.streaming.pending.contains(&RenderContentKind::Objects));

    frames.extend(advanced.into_values());

    if is_done {
      return frames;
    }

    std::thread::sleep(Duration::from_millis(2));
  }

  panic!("the spawned objects never finished");
}

fn advance(world: &mut World, count: usize) -> Vec<RenderSceneFrame> {
  (0..count)
    .flat_map(|_| world.advance_scenes(Instant::now(), HashMap::new()).into_values())
    .collect()
}

fn posed(mut object: WorldHostObject, pose: Option<Arc<str>>) -> WorldHostObject {
  object.model.pose = pose;
  object
}

fn animated(mut object: WorldHostObject) -> WorldHostObject {
  object.model.is_animated = true;
  object
}

fn attached(object: WorldHostObject, parent: u64, bone: &str) -> WorldHostObject {
  WorldHostObject {
    attachment: Some(WorldHostAttachment {
      parent: WorldObjectKey::new(parent),
      bone: Arc::from(bone),
      is_root_locked: false,
    }),
    ..object
  }
}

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

/// Returns the most models one frame posted, and whether every frame reported `is_covered` as asked. Frames are 50 ms
/// apart so models are read between them.
fn post_spawn_models(is_covered: bool) -> (usize, bool) {
  let names: Vec<String> = (0..40).map(|index| format!("box{index}")).collect();
  let Shown { mut world, viewport } = show(TestLevelSource {
    spawn: Some(WorldLevelSpawn {
      visuals: names.clone(),
      objects: (0..40)
        .map(|index| WorldSpawnObject {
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

// The scene is told as well, to pace its own intake the same way.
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
  let object = |index: u32, visual: u32| WorldSpawnObject {
    index,
    group: PROP,
    visual,
    transform: Mat4::IDENTITY.to_cols_array(),
  };
  let Shown { mut world, .. } = show(TestLevelSource {
    spawn: Some(WorldLevelSpawn {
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
    spawn: Some(WorldLevelSpawn {
      visuals: vec![String::from("box")],
      objects: vec![WorldSpawnObject {
        index: 0,
        group: PROP,
        visual: 0,
        transform: Mat4::IDENTITY.to_cols_array(),
      }],
      detail: 0.0,
    }),
    visuals: vec![String::from("box")],
    fallback: Some(StaticObjectSkyVisibility::OPEN),
    ..TestLevelSource::default()
  });
  let lit: Vec<Option<StaticObjectSkyVisibility>> = advance_until_done(&mut world)
    .iter()
    .flat_map(|frame| &frame.updates)
    .filter_map(|update| match update {
      RenderSceneUpdate::AddObject { place, .. } => Some(place.lighting),
      _ => None,
    })
    .collect();

  assert_eq!(lit, [Some(StaticObjectSkyVisibility::OPEN)]);
}

#[test]
fn stands_hosted_objects_in_place_of_the_spawn_once_the_provider_answers() {
  let Shown { mut world, viewport } = show(TestLevelSource {
    spawn: Some(WorldLevelSpawn {
      visuals: vec![String::from("box")],
      objects: vec![WorldSpawnObject {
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

  // `Waiting` keeps the spawned objects unloaded.
  for frame in advance(&mut world, 20) {
    assert!(frame.streaming.pending.contains(&RenderContentKind::Objects));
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

  // The same revision appends, merges and posts nothing.
  assert_eq!(Stood::count(&advance(&mut world, 30)), Stood::default());
  assert_eq!(provider.appended.load(Ordering::SeqCst), 1);

  // A new revision with equal objects changes nothing, even with the visual in another `Arc`.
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

  // One object left, one moved and one is new: the first two are removed, the last two are placed once lit.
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

  // A movable object with a new transform takes an update, with nothing removed or placed.
  provider.set(2, vec![movable(1, &crate_visual, 3.0), hosted(2, &crate_visual, 1.0)]);

  let frames: Vec<RenderSceneFrame> = advance(&mut world, 3);
  let updates: Vec<StaticObjectTransform> = list_transform_updates(&frames);

  assert_eq!(Stood::count(&frames), Stood::default());
  assert_eq!(updates.len(), 1, "{updates:?}");
  assert_eq!(updates[0].transform, Mat4::from_translation(Vec3::new(3.0, 0.0, 0.0)));
  assert!(!updates[0].is_teleport);

  // Between revisions only movable objects take the provider's transforms.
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

pub(super) fn first_person(key: u64, visual: &Arc<str>, parent: Option<u64>) -> WorldHostObject {
  WorldHostObject {
    group: None,
    mobility: WorldObjectMobility::FirstPerson,
    attachment: parent.map(|parent| WorldHostAttachment {
      parent: WorldObjectKey::new(parent),
      bone: Arc::from(TestLevelSource::BONE),
      is_root_locked: true,
    }),
    ..hosted(key, visual, 0.0)
  }
}

// The attached object's key is before its parent's, so it must wait. Its transform is an offset from the bone.
#[test]
fn stands_first_person_objects_unestimated_and_leaves_an_attached_one_to_its_parent() {
  let Shown { mut world, viewport } = show(TestLevelSource {
    visuals: vec![String::from("hands")],
    skeletons: HashMap::from([(String::from("hands"), TestLevelSource::one_bone_skeleton())]),
    ..TestLevelSource::default()
  });
  let provider: Arc<TestObjectProvider> = Arc::new(TestObjectProvider::default());
  let hands: Arc<str> = Arc::from("hands");

  world.set_object_provider(viewport, Arc::clone(&provider) as Arc<dyn WorldObjectProvider>);
  provider.set(
    1,
    vec![
      first_person(1, &hands, Some(2)),
      animated(first_person(2, &hands, None)),
    ],
  );

  let mut frames: Vec<RenderSceneFrame> = advance_until_done(&mut world);
  let started: Instant = Instant::now();

  while Stood::count(&frames).added < 2 {
    assert!(started.elapsed() < WAIT, "the attached object never stood");
    frames.extend(advance(&mut world, 1));
    std::thread::sleep(Duration::from_millis(2));
  }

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

  assert_eq!(
    updates.iter().map(|update| update.transform).collect::<Vec<Mat4>>(),
    [
      Mat4::from_translation(Vec3::new(1.0, 0.0, 0.0)),
      Mat4::from_translation(Vec3::new(3.0, 0.0, 0.0))
    ],
    "the parent, then the attached one from its bone"
  );
}

#[test]
fn stands_a_static_attached_object_at_its_parents_bone_in_its_parents_light() {
  let crate_visual: Arc<str> = Arc::from("crate");
  let mut streamed: Streamed = Streamed::start(vec![
    attached(hosted(1, &crate_visual, 2.0), 2, TestLevelSource::BONE),
    animated(movable(2, &crate_visual, -30.0)),
  ]);
  let updates: Vec<RenderSceneUpdate> = streamed.stream_until(|it| it.find(1).standing.is_some());
  let place: StaticModelPlace = updates
    .iter()
    .find_map(|update| match update {
      RenderSceneUpdate::AddObject { place, .. } if place.object == 1 => Some(*place),
      _ => None,
    })
    .expect("the attached object placed");
  let lighting: Lighting = streamed.find(2).place.lighting;

  assert_eq!(place.mobility, StaticModelMobility::Movable, "its bone moves it");
  assert!(lighting.is_some());
  assert_eq!(place.lighting, lighting);
  assert_eq!(streamed.objects.count_estimate_requests(), 1, "its parent's alone");
  assert_eq!(streamed.find_placed(1), Some(-28.0), "in the frame it stands");

  streamed.move_to(2, 20.0);
  streamed.stream(Duration::ZERO);
  assert_eq!(streamed.find_placed(1), Some(22.0));

  streamed.stream_until(|it| it.is_settled(2));

  let lit: Vec<StaticObjectLighting> = list_lighting_updates(&streamed.stream(Duration::from_millis(500)));

  assert_eq!(lit.len(), 2, "{lit:?}");
  assert_ne!(lit[0].lighting, lighting, "darker under the roof");
  assert_eq!(lit[0].lighting, lit[1].lighting);
  assert_eq!(streamed.objects.count_estimate_requests(), 2);
}

#[test]
fn draws_nothing_attached_to_a_bone_the_parent_lacks() {
  let crate_visual: Arc<str> = Arc::from("crate");
  let mut streamed: Streamed = Streamed::start(vec![
    animated(movable(1, &crate_visual, -30.0)),
    attached(hosted(2, &crate_visual, 0.0), 1, "socket_lost"),
    hosted(3, &crate_visual, -30.0),
    attached(hosted(4, &crate_visual, 0.0), 3, TestLevelSource::BONE),
  ]);

  streamed.stream_until(|it| it.find(2).is_bone_missing && it.find(4).is_bone_missing);

  assert!(streamed.is_settled(1) && streamed.is_settled(3));
  assert_eq!(
    (streamed.find(2).standing, streamed.find(4).standing),
    (None, None),
    "neither one with other bones nor one with none"
  );
}

type Lighting = Option<StaticObjectSkyVisibility>;

pub(super) struct Streamed {
  pub objects: LevelObjects,
  pub animation: LevelAnimation,
  lights: LevelLights,
  provider: Arc<TestObjectProvider>,
  source: Arc<dyn WorldSceneSource>,
  reads: Arc<TestLevelReads>,
  camera: CameraFrame,
}

impl Streamed {
  /// Streams `hosted` over a level with a roof three metres up beyond five metres along `x`.
  pub(super) fn start(hosted: Vec<WorldHostObject>) -> Self {
    let streamed: Self = Self::open(true);

    streamed.provider.set(1, hosted);
    streamed
  }

  fn open(is_shown: bool) -> Self {
    let workers: LoadWorkers = create_workers();
    let corners: [Vec3; 4] = [
      Vec3::new(5.0, 3.0, -500.0),
      Vec3::new(500.0, 3.0, -500.0),
      Vec3::new(500.0, 3.0, 500.0),
      Vec3::new(5.0, 3.0, 500.0),
    ];
    // Wound both ways, so it blocks rays from either side.
    let roof: BvhTracer = BvhTracer::new(&corners, &[[0, 1, 2], [0, 2, 3], [2, 1, 0], [3, 2, 0]]);
    let source: TestLevelSource = TestLevelSource {
      visuals: vec![String::from("crate")],
      skeletons: HashMap::from([(String::from("crate"), TestLevelSource::one_bone_skeleton())]),
      hemi: Some(Arc::new(HemiEstimator::new(Arc::new(roof), &[]))),
      ..TestLevelSource::default()
    };
    let reads: Arc<TestLevelReads> = Arc::clone(&source.reads);
    let source: Arc<dyn WorldSceneSource> = Arc::new(source);
    let mut objects: LevelObjects = LevelObjects::start(Arc::clone(&source), &workers);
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
      lights: LevelLights::new(XrayEngine::Vanilla),
      provider,
      source,
      reads,
      camera: CameraFrame::default(),
    }
  }

  fn stream(&mut self, step: Duration) -> Vec<RenderSceneUpdate> {
    self.stream_at(Instant::now(), step)
  }

  fn stream_at(&mut self, now: Instant, step: Duration) -> Vec<RenderSceneUpdate> {
    let mut updates: Vec<RenderSceneUpdate> = Vec::new();
    let hidden: SpawnFilter<'_> = SpawnFilter {
      groups: HiddenSpawnGroups::default(),
      objects: &[],
    };

    self.objects.stream(
      &mut updates,
      &mut self.animation,
      StreamingContext {
        now,
        step,
        hidden,
        camera: Some(self.camera),
      },
      &mut self.lights,
    );

    updates
  }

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

  pub(super) fn find(&self, key: u64) -> &WantedObject {
    self
      .objects
      .get_wanted()
      .find(WorldObjectKey::new(key))
      .expect("the object wanted")
  }

  fn find_bone(&mut self, key: u64, bone: &Arc<str>) -> Option<Mat4> {
    let handle: ProxyHandle<RenderObject> = self.find(key).standing?;

    self.animation.find_bone(handle, bone, &self.source)
  }

  /// Has every posted model's textures uploaded, as the scene reports them.
  fn settle(&mut self, posted: &[RenderSceneUpdate]) {
    let settled: Vec<ProxyHandle<RenderModel>> = posted
      .iter()
      .filter_map(|update| match update {
        RenderSceneUpdate::AddModel { handle, .. } => Some(*handle),
        _ => None,
      })
      .collect();

    self.objects.settle_models(&settled);
  }

  fn is_settled(&self, key: u64) -> bool {
    let object: &WantedObject = self.find(key);

    object.standing.is_some() && object.lighting == ObjectLighting::Settled
  }

  /// Poses the objects and returns where along `x` that moves the one at `key`.
  fn find_placed(&mut self, key: u64) -> Option<f32> {
    let handle: Option<ProxyHandle<RenderObject>> = self.find(key).standing;
    let mut updates: Vec<RenderSceneUpdate> = Vec::new();

    self.animation.pose(&mut updates, &self.source, Duration::ZERO);

    updates.iter().find_map(|update| match update {
      RenderSceneUpdate::UpdateTransforms(moved) => moved
        .iter()
        .find(|moved| Some(moved.handle) == handle)
        .map(|moved| moved.transform.w_axis.x),
      _ => None,
    })
  }

  fn move_to(&self, key: u64, x: f32) {
    self.provider.update_transforms_once(vec![WorldHostTransform {
      key: WorldObjectKey::new(key),
      transform: Mat4::from_translation(Vec3::new(x, 0.0, 0.0)),
      is_teleport: false,
    }]);
  }
}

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

  // Results are taken after the frame's moves, so the next move still finds the request in flight.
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

  // Under the roof with the result received, nothing is posted until time passes.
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

  // Each 0.1 s step moves a tenth of the way, until the rest is within half a byte.
  let step: Duration = Duration::from_millis(100);
  let share: f32 = 0.1;
  let (target, mut expected): (StaticObjectSkyVisibility, StaticObjectSkyVisibility) =
    (sheltered.unwrap(), open.unwrap());
  let mut frames: usize = 0;

  loop {
    let lit: Vec<StaticObjectLighting> = list_lighting_updates(&streamed.stream(step));

    if lit.is_empty() {
      break;
    }

    frames += 1;
    expected = StaticObjectSkyVisibility {
      cube: std::array::from_fn(|face| expected.cube[face] + (target.cube[face] - expected.cube[face]) * share),
      sky: expected.sky + (target.sky - expected.sky) * share,
    };

    let drawn: StaticObjectSkyVisibility = lit[0].lighting.unwrap();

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
  assert!(streamed.objects.get_wanted().find(WorldObjectKey::new(1)).is_none());
}

// The result still on its way belongs to the object's old place and must be ignored.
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

// A new host's first frame keeps the models of the objects it lists again and drops the rest.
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
    streamed.objects.get_wanted().find(WorldObjectKey::new(2)).is_none(),
    "not listed, it goes"
  );
}

fn crate_model() -> WorldObjectModel {
  WorldObjectModel {
    visual: Arc::from("crate"),
    pose: None,
    is_animated: false,
  }
}

#[test]
fn reads_models_given_ahead_unshown_so_its_hosts_objects_stand_on_them() {
  let crate_visual: Arc<str> = Arc::from("crate");
  let mut streamed: Streamed = Streamed::open(false);

  streamed.objects.preload_models(&[crate_model()]);
  streamed.stream_until(|streamed| streamed.objects.is_done());

  assert_eq!(streamed.objects.count_models(), (1, 1), "the model given, read");
  assert!(
    streamed.objects.get_wanted().find(WorldObjectKey::new(1)).is_none(),
    "nothing placed"
  );

  streamed.objects.set_shown(true);
  streamed.provider.set(1, vec![hosted(1, &crate_visual, -30.0)]);
  streamed.stream_until(|streamed| streamed.is_settled(1));

  assert_eq!(streamed.objects.count_models(), (1, 1), "no model read again");
}

/// Counts the lights set and the lights removed.
fn count_lights(updates: &[RenderSceneUpdate]) -> (usize, usize) {
  let count = |is_counted: fn(&RenderSceneUpdate) -> bool| updates.iter().filter(|update| is_counted(update)).count();

  (
    count(|update| matches!(update, RenderSceneUpdate::SetLight { .. })),
    count(|update| matches!(update, RenderSceneUpdate::RemoveLight(_))),
  )
}

#[test]
fn lights_the_objects_of_a_shown_scene_and_follows_the_provider_and_the_source() {
  let crate_visual: Arc<str> = Arc::from("crate");
  let list = |key: u64| {
    (
      vec![hosted(key, &crate_visual, -30.0)],
      vec![hosted_light(key, &light(5.0, false), -30.0)],
    )
  };
  let count_reads = |reads: &TestLevelReads| reads.object_lights.load(Ordering::SeqCst);
  let mut streamed: Streamed = Streamed::open(false);
  let (objects, lights) = list(1);

  streamed.provider.set_lit(1, objects, lights);
  streamed.stream(Duration::ZERO);

  assert_eq!(count_reads(&streamed.reads), 0, "nothing read while hidden");

  streamed.objects.set_shown(true);

  let updates: Vec<RenderSceneUpdate> = streamed.stream_until(|streamed| streamed.is_settled(1));

  assert_eq!(count_lights(&updates), (1, 0));

  let other: Arc<TestObjectProvider> = Arc::new(TestObjectProvider::default());
  let (objects, lights) = list(2);

  other.set_lit(1, objects, lights);
  streamed
    .objects
    .set_provider(&mut Vec::new(), &mut streamed.animation, other);

  let updates: Vec<RenderSceneUpdate> = streamed.stream_until(|streamed| streamed.is_settled(2));

  assert_eq!(
    count_lights(&updates),
    (1, 1),
    "the light of the other provider's object"
  );

  let newer: TestLevelSource = TestLevelSource::default();
  let reads: Arc<TestLevelReads> = Arc::clone(&newer.reads);

  streamed
    .objects
    .reload_lights(&(Arc::new(newer) as Arc<dyn WorldSceneSource>));

  let mut updates: Vec<RenderSceneUpdate> = streamed.stream_until(|streamed| streamed.objects.is_done());

  updates.extend(streamed.stream(Duration::ZERO));

  assert_eq!(count_reads(&reads), 1);
  assert_eq!(count_lights(&updates), (1, 0), "set again from the newer source");
}

fn count_removed_models(updates: &[RenderSceneUpdate]) -> usize {
  updates
    .iter()
    .filter(|update| matches!(update, RenderSceneUpdate::RemoveModel(_)))
    .count()
}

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

#[test]
fn lets_the_oldest_unused_models_past_the_cap_go_a_few_a_frame() {
  let mut streamed: Streamed = Streamed::open(false);
  let models: Vec<WorldObjectModel> = (0..ObjectModels::MOST_UNUSED + 40)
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
    [ObjectModels::LET_GO_PER_FRAME, ObjectModels::LET_GO_PER_FRAME, 8, 0, 0]
  );
  assert_eq!(
    count_removed_models(&streamed.stream_at(now + ObjectModels::UNUSED_GRACE, Duration::ZERO)),
    ObjectModels::LET_GO_PER_FRAME,
    "the rest leave after their grace"
  );
}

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
    count_removed_models(&streamed.stream_at(read + ObjectModels::UNUSED_GRACE, Duration::ZERO)),
    0,
    "kept past the first grace"
  );
  assert_eq!(
    count_removed_models(&streamed.stream_at(again + ObjectModels::UNUSED_GRACE, Duration::ZERO)),
    1,
    "taken out after the second"
  );
}

// The refusal must outlast the grace period, so the model is neither read nor refused again.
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

  let past: Instant = read + ObjectModels::UNUSED_GRACE;

  assert_eq!(count_removed_models(&streamed.stream_at(past, Duration::ZERO)), 0);

  streamed.provider.set(1, vec![hosted(1, &crate_visual, -30.0)]);
  streamed.stream_at(past, Duration::ZERO);

  assert_eq!(streamed.objects.count_models(), (1, 1), "no model read again");
  assert_eq!(streamed.objects.list_failures().len(), 1);
}

#[test]
fn lists_a_visual_that_does_not_read_once_however_often_it_is_asked_for() {
  let mut streamed: Streamed = Streamed::open(false);
  let missing: WorldObjectModel = WorldObjectModel {
    visual: Arc::from("missing"),
    ..crate_model()
  };

  streamed.objects.preload_models(&[
    missing.clone(),
    WorldObjectModel {
      pose: Some(Arc::from("idle_0")),
      ..missing
    },
  ]);
  streamed.stream_until(|streamed| streamed.objects.is_done());

  assert_eq!(streamed.objects.list_failures().len(), 1);
}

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
  objects.stream(
    &mut Vec::new(),
    &mut animation,
    StreamingContext {
      now: Instant::now(),
      step: Duration::ZERO,
      hidden,
      camera: None,
    },
    &mut LevelLights::new(XrayEngine::Vanilla),
  );

  assert_eq!(reads.spawn.load(Ordering::SeqCst), 0);
}

#[test]
fn stands_an_object_in_play_once_its_textures_and_skeleton_are_ready() {
  let crate_visual: Arc<str> = Arc::from("crate");
  let mut streamed: Streamed = Streamed::start(vec![
    first_person(1, &crate_visual, Some(2)),
    animated(first_person(2, &crate_visual, None)),
  ]);

  streamed.objects.set_opened(true);

  let mut posted: Vec<RenderSceneUpdate> = streamed.stream_until(|it| it.objects.count_models() == (2, 2));

  posted.extend(streamed.stream(Duration::ZERO));
  assert_eq!(streamed.find(2).standing, None, "its textures still load");
  assert!(!streamed.objects.is_done(), "a wait for the scene waits for it too");

  streamed.settle(&posted);

  let started: Instant = Instant::now();
  let placed: Vec<RenderSceneUpdate> = loop {
    assert!(started.elapsed() < WAIT, "the objects never stood");
    // Takes in the skeleton read meanwhile, as each frame does.
    streamed.animation.take_skeletons();

    let updates: Vec<RenderSceneUpdate> = streamed.stream(Duration::ZERO);

    if streamed.find(2).standing.is_some() {
      break updates;
    }

    std::thread::sleep(Duration::from_millis(2));
  };

  assert_eq!(streamed.animation.count_pending_skeletons(), 0);
  assert_eq!(
    placed
      .iter()
      .filter(|update| matches!(update, RenderSceneUpdate::AddObject { .. }))
      .count(),
    2,
    "what hangs on it comes in the same frame"
  );
  assert!(streamed.objects.is_done());
}

#[test]
fn stands_objects_before_their_textures_while_covered() {
  let crate_visual: Arc<str> = Arc::from("crate");
  let mut streamed: Streamed = Streamed::start(vec![first_person(1, &crate_visual, None)]);

  streamed.objects.set_opened(true);
  streamed.stream_until(|it| it.objects.count_models() == (1, 1));
  streamed.stream(Duration::ZERO);
  assert_eq!(streamed.find(1).standing, None);

  streamed.objects.set_covered(true);
  streamed.stream(Duration::ZERO);
  assert!(streamed.find(1).standing.is_some());
}

#[test]
fn keeps_the_models_its_host_names_resident_without_an_object() {
  let mut streamed: Streamed = Streamed::open(true);

  streamed.provider.set_resident(1, vec![crate_model()]);
  streamed.stream_until(|it| it.objects.count_models() == (1, 1));

  let past: Instant = Instant::now() + ObjectModels::UNUSED_GRACE * 2;

  assert_eq!(count_removed_models(&streamed.stream_at(past, Duration::ZERO)), 0);

  // Named no longer, it goes after the grace of any unused model.
  streamed.provider.set(2, Vec::new());
  streamed.stream_at(past, Duration::ZERO);
  assert_eq!(
    count_removed_models(&streamed.stream_at(past + ObjectModels::UNUSED_GRACE, Duration::ZERO)),
    1
  );
}

#[test]
fn stands_an_object_in_play_once_its_scene_reports_the_model_settled() {
  let Shown { mut world, viewport } = show(TestLevelSource {
    visuals: vec![String::from("crate")],
    ..TestLevelSource::default()
  });
  let provider: Arc<TestObjectProvider> = Arc::new(TestObjectProvider::default());

  world.set_object_provider(viewport, Arc::clone(&provider) as Arc<dyn WorldObjectProvider>);

  let scene: RenderSceneId = *world
    .advance_scenes(Instant::now(), HashMap::new())
    .keys()
    .next()
    .expect("a scene");
  let mut advance = |settled_models: Vec<ProxyHandle<RenderModel>>| -> Vec<RenderSceneUpdate> {
    let feedback: RenderSceneFeedback = RenderSceneFeedback {
      has_been_ready: true,
      settled_models,
      ..RenderSceneFeedback::default()
    };

    world
      .advance_scenes(Instant::now(), HashMap::from_iter([(scene, feedback)]))
      .into_values()
      .flat_map(|frame| frame.updates)
      .collect()
  };
  let is_added = |updates: &[RenderSceneUpdate]| {
    updates
      .iter()
      .any(|update| matches!(update, RenderSceneUpdate::AddObject { .. }))
  };

  advance(Vec::new());
  provider.set(1, vec![first_person(1, &Arc::from("crate"), None)]);

  let started: Instant = Instant::now();
  let model: ProxyHandle<RenderModel> = loop {
    assert!(started.elapsed() < WAIT, "the model was never posted");

    let updates: Vec<RenderSceneUpdate> = advance(Vec::new());

    assert!(!is_added(&updates));

    if let Some(handle) = updates.iter().find_map(|update| match update {
      RenderSceneUpdate::AddModel { handle, .. } => Some(*handle),
      _ => None,
    }) {
      break handle;
    }

    std::thread::sleep(Duration::from_millis(2));
  };

  assert!(!is_added(&advance(Vec::new())), "its textures still load");
  assert!(is_added(&advance(vec![model])));
}

// The way is measured once, so the object does not follow the socket as it moves on.
#[test]
fn draws_a_launched_object_on_the_way_from_the_socket_it_left() {
  let crate_visual: Arc<str> = Arc::from("crate");
  let mut streamed: Streamed = Streamed::start(vec![
    animated(movable(1, &crate_visual, -30.0)),
    movable(2, &crate_visual, -20.0),
  ]);

  streamed.stream_until(|it| it.find(1).standing.is_some() && it.find(2).standing.is_some());

  let bone: Arc<str> = Arc::from(TestLevelSource::BONE);
  let started: Instant = Instant::now();

  while streamed.find_bone(1, &bone).is_none() {
    assert!(started.elapsed() < WAIT, "the skeleton never came");
    std::thread::sleep(Duration::from_millis(2));
  }

  let mut launch = |share: Option<f32>, x: f32| -> f32 {
    streamed
      .provider
      .launches
      .lock()
      .unwrap()
      .extend(share.map(|share| WorldHostLaunch {
        object: WorldObjectKey::new(2),
        from: WorldHostSocket {
          object: WorldObjectKey::new(1),
          bone: Arc::clone(&bone),
          offset: Vec3::X,
        },
        share,
      }));
    streamed.move_to(2, x);
    streamed.stream(Duration::ZERO);

    streamed.find(2).place.transform.w_axis.x
  };

  assert_eq!(launch(Some(1.0), -20.0), -29.0, "at the socket");
  assert_eq!(launch(Some(0.5), -18.0), -22.5, "half of nine metres off");
  assert_eq!(launch(None, -16.0), -16.0);
  assert_eq!(launch(Some(1.0), -15.0), -29.0, "a new launch is measured anew");
}
