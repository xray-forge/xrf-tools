//! Bodies of online creatures, read once for each visual.

use std::sync::Arc;
use std::time::Duration;

use xrf_collections::BTreeMap;
use xrf_game_graph::GraphVertexId;
use xrf_game_loop::{LoopSystem, LoopTime};
use xrf_game_objects::{
  EntityName, ObjectCreature, ObjectId, ObjectRecord, ObjectRegistry, ObjectSwitching, ObjectVisual,
};

use crate::body::creature_bodies::CreatureBodies;
use crate::body::creature_bodies_context::CreatureBodiesContext;
use crate::fixtures::fixture_skeletons::FixtureSkeletons;
use crate::model::body_model_cache::BodyModelCache;

const VISUAL: &str = FixtureSkeletons::VISUAL;

struct Scene {
  objects: ObjectRegistry,
  bodies: CreatureBodies,
  models: BodyModelCache,
  skeletons: Arc<FixtureSkeletons>,
  time: LoopTime,
}

impl Scene {
  fn new() -> Self {
    let skeletons: Arc<FixtureSkeletons> = Arc::new(FixtureSkeletons::of_fixture());

    Self {
      objects: ObjectRegistry::default(),
      bodies: CreatureBodies::default(),
      models: BodyModelCache::new(Arc::clone(&skeletons) as _, BTreeMap::new()),
      skeletons,
      time: LoopTime::new(Duration::from_millis(10)),
    }
  }

  fn add(&mut self, visual: Option<&str>) -> ObjectId {
    let id: ObjectId = self
      .objects
      .create(
        ObjectRecord {
          entity: EntityName::new("stalker"),
          name: String::from("stalker"),
          position: Default::default(),
          direction: Default::default(),
          game_vertex: Some(GraphVertexId::of_index(0)),
          placement: None,
          story_id: None,
          switching: ObjectSwitching::ByDistance,
          is_level_scoped: false,
        },
        None,
      )
      .expect("expect the object created");

    self.objects.set_creature(id, ObjectCreature { health: 1.0 });

    if let Some(visual) = visual.and_then(ObjectVisual::of_name) {
      self.objects.set_visual(id, visual);
    }

    self.objects.bring_online(id, 0);

    id
  }

  fn step(&mut self) {
    self.bodies.apply_deferred(&self.objects.take_lifecycle());
    self
      .bodies
      .step(
        &self.time,
        CreatureBodiesContext {
          objects: &self.objects,
          models: &mut self.models,
        },
      )
      .expect("expect the step to run");
    self.time.tick += 1;
  }
}

// A creature spawned in play has a body from its next step. A second one with the same visual shares the read.
#[test]
fn gives_a_creature_coming_online_in_play_its_visuals_body_read_once() {
  let mut scene: Scene = Scene::new();

  scene.step();

  let first: ObjectId = scene.add(Some(VISUAL));
  let second: ObjectId = scene.add(Some(&format!("{VISUAL}.ogf")));

  assert!(scene.bodies.needs_bodies(&scene.objects));
  scene.step();
  assert!(!scene.bodies.needs_bodies(&scene.objects));

  let body = scene
    .bodies
    .get(first)
    .expect("expect the spawned creature to have a body");

  assert_eq!(&*body.visual, VISUAL);
  assert_eq!(body.model.get_boxes().len(), 1);
  assert_eq!(scene.bodies.get(second), Some(body));
  assert_eq!(scene.skeletons.count_reads(), 1);
  assert_eq!(scene.bodies.get_bodies().get_changed_tick(first), Some(1));
}

// The skeleton is read once, whatever the number of steps.
#[test]
fn reports_a_creature_whose_skeleton_does_not_read() {
  let mut scene: Scene = Scene::new();
  let broken: ObjectId = scene.add(Some("monsters\\missing\\missing"));
  let bare: ObjectId = scene.add(None);

  scene.step();
  scene.step();

  assert!(!scene.bodies.needs_bodies(&scene.objects), "asked for once");
  assert!(scene.bodies.get(broken).is_none());
  assert!(
    scene
      .bodies
      .get_missing()
      .get(broken)
      .is_some_and(|reason| reason.contains("monsters\\missing\\missing") && reason.contains("does not read")),
    "{:?}",
    scene.bodies.get_missing().get(broken)
  );
  assert!(
    scene
      .bodies
      .get_missing()
      .get(bare)
      .is_some_and(|reason| reason.contains("names no visual"))
  );
  assert_eq!(scene.skeletons.count_reads(), 1);
  assert_eq!(scene.models.count(), (1, 1));
}

#[test]
fn drops_bodies_offline_and_follows_a_changed_visual() {
  let mut scene: Scene = Scene::new();
  let creature: ObjectId = scene.add(Some(VISUAL));

  scene.step();
  scene.objects.set_visual(
    creature,
    ObjectVisual::of_name("monsters\\missing\\missing").expect("a name"),
  );
  scene.step();

  assert!(scene.bodies.get(creature).is_none());
  assert!(scene.bodies.get_missing().contains(creature));

  scene.objects.take_offline(creature);
  scene.step();

  assert!(!scene.bodies.get_missing().contains(creature));
  assert!(scene.bodies.get_bodies().is_empty());
}

#[test]
fn prefetches_each_visual_once() {
  let mut scene: Scene = Scene::new();

  scene.models.prefetch([VISUAL, VISUAL, "monsters\\missing\\missing"]);

  assert_eq!(scene.skeletons.count_reads(), 2);
  assert!(scene.models.find_or_read(VISUAL).is_ok());
  assert_eq!(scene.skeletons.count_reads(), 2);
  assert_eq!(scene.models.find_material("flesh"), BodyModelCache::NO_MATERIAL);
}
