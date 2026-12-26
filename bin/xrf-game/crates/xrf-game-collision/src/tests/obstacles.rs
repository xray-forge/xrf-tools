//! Follows the registry's online objects as obstacles in the level's physics, step by step.

use std::f32::consts::FRAC_PI_2;
use std::sync::Arc;

use xrf_game_objects::{
  ObjectCreature, ObjectId, ObjectItem, ObjectPlace, ObjectRecord, ObjectRegistry, ObjectSwitching, ObjectVisual,
};
use xrf_math::glam::Vec3;
use xrf_physics::PhysicsWorld;
use xrf_spawn::ClsId;

use crate::creature::creature_body_definition::CreatureBodyDefinition;
use crate::creature::creature_shape::CreatureShape;
use crate::creature::creature_shapes::CreatureShapes;
use crate::fixtures::fixture_shells::FixtureShells;
use crate::obstacle::obstacle_form::ObstacleForm;
use crate::obstacle::obstacles::Obstacles;
use crate::obstacle::obstacles_context::ObstaclesContext;
use crate::shell::shell_cache::ShellCache;

/// Objects in a registry over an empty level, their obstacles synced on demand.
struct Scene {
  objects: ObjectRegistry,
  player: ObjectId,
  obstacles: Obstacles,
  shells: ShellCache,
  creatures: CreatureShapes,
  physics: PhysicsWorld,
}

impl Scene {
  fn new() -> Self {
    let mut objects: ObjectRegistry = ObjectRegistry::default();
    let player: ObjectId = Self::create(&mut objects, "actor", ClsId::SActor, Vec3::ZERO);

    objects.set_creature(player, ObjectCreature { health: 1.0 });
    objects.bring_online(player, 0);

    let man: Arc<CreatureShape> = Arc::new(
      CreatureShape::of_body(&CreatureBodyDefinition {
        height: 1.8,
        radius: 0.35,
        center_height: None,
        mass: 80.0,
        knockdown_speed: CreatureShape::KNOCKDOWN_SPEED,
        killing_impulse_factor: CreatureShape::FATAL_FACTOR,
      })
      .expect("a man's form"),
    );

    Self {
      objects,
      player,
      obstacles: Obstacles::default(),
      shells: ShellCache::new(Arc::new(FixtureShells::of_fixture())),
      creatures: CreatureShapes::new(["stalker", "actor"].map(|section| (String::from(section), Arc::clone(&man)))),
      physics: PhysicsWorld::new().expect("a world"),
    }
  }

  fn create(objects: &mut ObjectRegistry, section: &str, class: ClsId, position: Vec3) -> ObjectId {
    objects
      .create(
        ObjectRecord {
          section: String::from(section),
          name: String::from(section),
          class,
          position,
          direction: Vec3::ZERO,
          game_vertex: Some(0),
          level_vertex: Some(0),
          story_id: None,
          spawn_id: ObjectRecord::NO_SPAWN_ID,
          switching: ObjectSwitching::ByDistance,
        },
        None,
      )
      .expect("expect the object created")
  }

  /// Adds an online object of `class` wearing `visual` at `position`.
  fn add(&mut self, class: ClsId, visual: &str, position: Vec3) -> ObjectId {
    let id: ObjectId = Self::create(&mut self.objects, "prop", class, position);

    self
      .objects
      .set_visual(id, ObjectVisual::of_name(visual).expect("a visual"));
    self.objects.bring_online(id, 0);

    id
  }

  /// Adds an online stalker at `position`, alive.
  fn add_stalker(&mut self, position: Vec3) -> ObjectId {
    let id: ObjectId = Self::create(&mut self.objects, "stalker", ClsId::AiStlS, position);

    self.objects.set_creature(id, ObjectCreature { health: 1.0 });
    self.objects.bring_online(id, 0);

    id
  }

  fn sync(&mut self) {
    self.sync_fallen(None);
  }

  /// As [`Self::sync`], with creature `fallen` off its feet.
  fn sync_fallen(&mut self, fallen: Option<ObjectId>) {
    self.obstacles.sync(ObstaclesContext {
      is_fallen: &|id| fallen == Some(id),
      objects: &self.objects,
      player: self.player,
      shells: &mut self.shells,
      creatures: &self.creatures,
      physics: &mut self.physics,
    });
  }

  /// Returns the height of what stands under `x, z`, looked for from 3 m up.
  fn find_top(&self, x: f32, z: f32) -> Option<f32> {
    self
      .physics
      .find_ground(Vec3::new(x, 3.0, z), 3.0)
      .expect("a ray in range")
  }
}

#[test]
fn stands_a_box_still_in_its_visuals_shell_where_its_record_puts_it() {
  let mut scene: Scene = Scene::new();
  let id: ObjectId = scene.add(ClsId::SInvBox, FixtureShells::CRATE, Vec3::new(4.0, 0.0, 2.0));

  scene.sync();

  assert_eq!(
    scene.obstacles.find(id).map(|entry| &entry.form),
    Some(&ObstacleForm::Prop {
      visual: Arc::from(FixtureShells::CRATE)
    })
  );
  assert!((scene.find_top(4.0, 2.0).expect("the box's top") - 1.0).abs() < 1e-3);
  assert_eq!(scene.find_top(6.0, 2.0), None, "nothing beside it");
}

#[test]
fn turns_a_props_shell_by_the_heading_its_record_holds() {
  let mut scene: Scene = Scene::new();
  let along_x: ObjectId = scene.add(ClsId::OPhysS, FixtureShells::PLANK, Vec3::new(0.0, 0.0, 0.0));
  let turned: ObjectId = scene.add(ClsId::OPhysS, FixtureShells::PLANK, Vec3::new(10.0, 0.0, 0.0));

  scene.objects.move_to(
    turned,
    ObjectPlace {
      direction: Vec3::new(0.0, FRAC_PI_2, 0.0),
      ..scene.objects.get_place(turned).expect("its place")
    },
  );
  scene.sync();

  assert_eq!(scene.obstacles.count(), 2, "{:?}", scene.obstacles.find(along_x));
  assert!(scene.find_top(0.8, 0.0).is_some(), "the unturned plank lies along x");
  assert_eq!(scene.find_top(0.0, 0.8), None);
  assert!(scene.find_top(10.0, 0.8).is_some(), "the turned plank lies along z");
  assert_eq!(scene.find_top(10.8, 0.0), None);
}

#[test]
fn removes_an_items_obstacle_once_it_is_held_and_stands_it_again_once_dropped() {
  let mut scene: Scene = Scene::new();
  let item: ObjectId = scene.add(ClsId::SFood, FixtureShells::CRATE, Vec3::ZERO);

  scene.objects.set_item(item, ObjectItem { condition: 1.0 });
  scene.sync();
  assert_eq!(scene.obstacles.count(), 1);

  scene.objects.transfer(item, Some(scene.player), 1);
  scene.sync();
  assert_eq!(scene.obstacles.count(), 0, "held by the player");
  assert_eq!(scene.find_top(0.0, 0.0), None);

  scene.objects.transfer(item, None, 2);
  scene.objects.move_to(
    item,
    ObjectPlace {
      position: Vec3::new(0.0, 0.0, 3.0),
      ..scene.objects.get_place(item).expect("its place")
    },
  );
  scene.sync();
  assert!(scene.find_top(0.0, 3.0).is_some(), "dropped where it was put");
}

#[test]
fn moves_a_living_creatures_form_with_it_and_drops_it_once_it_dies_or_goes_offline() {
  let mut scene: Scene = Scene::new();
  let stalker: ObjectId = scene.add_stalker(Vec3::ZERO);

  scene.sync();
  assert!((scene.find_top(0.0, 0.0).expect("the stalker's head") - 1.8).abs() < 1e-3);

  scene.objects.move_to(
    stalker,
    ObjectPlace {
      position: Vec3::new(5.0, 0.0, 0.0),
      ..scene.objects.get_place(stalker).expect("its place")
    },
  );
  scene.sync();
  assert_eq!(scene.find_top(0.0, 0.0), None, "gone from where it stood");
  assert!(scene.find_top(5.0, 0.0).is_some(), "standing where it walked");

  scene.objects.set_creature(stalker, ObjectCreature { health: 0.0 });
  scene.sync();
  assert_eq!(scene.find_top(5.0, 0.0), None, "a body is not an obstacle");

  scene.objects.set_creature(stalker, ObjectCreature { health: 1.0 });
  scene.sync();
  scene.objects.take_offline(stalker);
  scene.sync();
  assert_eq!(scene.obstacles.count(), 0, "offline");
}

#[test]
fn a_creature_off_its_feet_is_no_obstacle_until_it_stands_again() {
  let mut scene: Scene = Scene::new();
  let stalker: ObjectId = scene.add_stalker(Vec3::ZERO);

  scene.sync();
  assert_eq!(scene.obstacles.count(), 1);
  scene.sync_fallen(Some(stalker));
  assert_eq!(scene.obstacles.count(), 0);
  assert_eq!(scene.find_top(0.0, 0.0), None);
  scene.sync();
  assert_eq!(scene.obstacles.count(), 1);
}

#[test]
fn lists_the_bodies_within_reach_of_any_point_by_how_far_each_reaches() {
  let mut scene: Scene = Scene::new();
  let first: ObjectId = scene.add_stalker(Vec3::ZERO);
  let second: ObjectId = scene.add_stalker(Vec3::X * 10.0);

  scene.sync();

  let find = |id: ObjectId| scene.obstacles.find(id).expect("an entry").position;
  let list = |centers: &[Vec3], reach: f32| -> Vec<Vec3> {
    scene
      .obstacles
      .list_near(centers, reach)
      .iter()
      .map(|body| body.place.position)
      .collect()
  };

  assert_eq!(list(&[Vec3::ZERO], 1.0), [find(first)]);
  assert_eq!(list(&[Vec3::ZERO, Vec3::X * 9.0], 1.0), [find(first), find(second)]);
  assert!(list(&[Vec3::X * 5.0], 1.0).is_empty());
}

#[test]
fn stands_neither_the_player_nor_an_object_of_a_class_without_a_shell_nor_a_visual_that_gives_none() {
  let mut scene: Scene = Scene::new();
  let zone: ObjectId = scene.add(ClsId::ZRadio, FixtureShells::CRATE, Vec3::ZERO);
  let missing: ObjectId = scene.add(ClsId::OPhysS, "physics\\missing", Vec3::ZERO);

  scene.sync();

  assert!(scene.obstacles.find(scene.player).is_none());
  assert!(scene.obstacles.find(zone).is_none());
  assert_eq!(
    scene.obstacles.find(missing).map(|entry| entry.obstacle),
    Some(None),
    "kept without a body, so its shell is not asked for again"
  );
  assert_eq!(scene.obstacles.count(), 0);
}
