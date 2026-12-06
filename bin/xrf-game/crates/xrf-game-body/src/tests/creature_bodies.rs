//! Holds which online creatures have bodies, read once per visual, and why any has none.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use xrf_game_loop::{LoopSystem, LoopTime};
use xrf_game_objects::{ObjectCreature, ObjectId, ObjectRecord, ObjectRegistry, ObjectSwitching, ObjectVisual};
use xrf_spawn::ClsId;

use crate::body::creature_bodies::CreatureBodies;
use crate::body::creature_bodies_context::CreatureBodiesContext;
use crate::fixtures::fixture_skeletons::FixtureSkeletons;
use crate::hit_box::hit_box_cache::HitBoxCache;

const VISUAL: &str = FixtureSkeletons::VISUAL;

/// Creatures in a registry, their bodies stepped tick by tick from skeletons counting their reads.
struct Scene {
  objects: ObjectRegistry,
  bodies: CreatureBodies,
  hit_boxes: HitBoxCache,
  skeletons: Arc<FixtureSkeletons>,
  time: LoopTime,
}

impl Scene {
  fn new() -> Self {
    let skeletons: Arc<FixtureSkeletons> = Arc::new(FixtureSkeletons::of_fixture());

    Self {
      objects: ObjectRegistry::default(),
      bodies: CreatureBodies::default(),
      hit_boxes: HitBoxCache::new(Arc::clone(&skeletons) as _, BTreeMap::new()),
      skeletons,
      time: LoopTime::new(Duration::from_millis(10)),
    }
  }

  /// Adds a creature wearing `visual`, none for `None`, online.
  fn add(&mut self, visual: Option<&str>) -> ObjectId {
    let id: ObjectId = self
      .objects
      .create(
        ObjectRecord {
          section: String::from("stalker"),
          name: String::from("stalker"),
          class: ClsId::AiStlS,
          position: Default::default(),
          direction: Default::default(),
          game_vertex: Some(0),
          level_vertex: Some(0),
          story_id: None,
          spawn_id: ObjectRecord::NO_SPAWN_ID,
          switching: ObjectSwitching::ByDistance,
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

  /// Hands on what was done to objects and steps once.
  fn step(&mut self) {
    self.bodies.apply_deferred(&self.objects.take_lifecycle());
    self
      .bodies
      .step(
        &self.time,
        CreatureBodiesContext {
          objects: &self.objects,
          hit_boxes: &mut self.hit_boxes,
        },
      )
      .expect("expect the step to run");
    self.time.tick += 1;
  }
}

// A creature brought online after the game opened, as one spawned in play, has a body from its next step, and a second
// wearing the same visual shares the one read.
#[test]
fn gives_a_creature_coming_online_in_play_its_visuals_body_read_once() {
  let mut scene: Scene = Scene::new();

  scene.step();

  let first: ObjectId = scene.add(Some(VISUAL));
  let second: ObjectId = scene.add(Some(&format!("{VISUAL}.ogf")));

  scene.step();

  let body = scene
    .bodies
    .get(first)
    .expect("expect the spawned creature to have a body");

  assert_eq!(&*body.visual, VISUAL);
  assert_eq!(body.hit_boxes.get_boxes().len(), 1);
  assert_eq!(scene.bodies.get(second), Some(body));
  assert_eq!(scene.skeletons.count_reads(), 1);
  assert_eq!(scene.bodies.get_bodies().get_changed_tick(first), Some(1));
}

// A visual whose skeleton does not read leaves its creature with a reason, read once however many steps pass.
#[test]
fn reports_a_creature_whose_skeleton_does_not_read() {
  let mut scene: Scene = Scene::new();
  let broken: ObjectId = scene.add(Some("monsters\\missing\\missing"));
  let bare: ObjectId = scene.add(None);

  scene.step();
  scene.step();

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
  assert_eq!(scene.hit_boxes.count(), (1, 1));
}

// Taken offline, a creature's body goes; changing its visual online gives it the new one's.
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

// The cache reads every visual asked for once, on the pool, and later asks find the read set.
#[test]
fn prefetches_each_visual_once() {
  let mut scene: Scene = Scene::new();

  scene.hit_boxes.prefetch([VISUAL, VISUAL, "monsters\\missing\\missing"]);

  assert_eq!(scene.skeletons.count_reads(), 2);
  assert!(scene.hit_boxes.find_or_read(VISUAL).is_ok());
  assert_eq!(scene.skeletons.count_reads(), 2);
  assert_eq!(scene.hit_boxes.find_material("flesh"), HitBoxCache::NO_MATERIAL);
}
