//! Reads ahead on the game's pool the visuals objects near the player will need once online.

use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_game_body::BodyModelCache;
use xrf_game_body::fixtures::fixture_skeletons::FixtureSkeletons;
use xrf_game_collision::ShellCache;
use xrf_game_collision::fixtures::fixture_shells::FixtureShells;
use xrf_game_objects::{ObjectCreature, ObjectId, ObjectVisual};
use xrf_job::parallel::ThreadPool;
use xrf_job::testing::create_test_pool;
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::fixtures::fixture_states::{LEVEL, record, walking_state};
use crate::state::game_caches::GameCaches;
use crate::state::game_state::GameState;

/// The walking test game with both caches reading ahead on a one-worker pool, through sources counting their reads.
struct Scene {
  game: GameState,
  pool: Arc<ThreadPool>,
  skeletons: Arc<FixtureSkeletons>,
  shells: Arc<FixtureShells>,
}

impl Scene {
  fn new() -> Self {
    let pool: Arc<ThreadPool> = Arc::new(create_test_pool(1));
    let skeletons: Arc<FixtureSkeletons> = Arc::new(FixtureSkeletons::of_fixture());
    let shells: Arc<FixtureShells> = Arc::new(FixtureShells::of_fixture());
    let mut game: GameState = walking_state();

    game.caches.set_visual_caches(
      BodyModelCache::new(Arc::clone(&skeletons) as _, BTreeMap::new()).with_pool(Arc::clone(&pool)),
      ShellCache::new(Arc::clone(&shells) as _).with_pool(Arc::clone(&pool)),
    );

    Self {
      game,
      pool,
      skeletons,
      shells,
    }
  }

  /// Adds an offline object `name` of `class` wearing `visual` at `position` on the played level.
  fn add(&mut self, name: &str, class: ClsId, position: Vec3, visual: &str) -> ObjectId {
    let objects = &mut self.game.world.objects;
    let id: ObjectId = objects
      .create(record(String::from(name), class, position, 900), Some(LEVEL))
      .expect("the object created");

    objects.set_visual(id, ObjectVisual::of_name(visual).expect("a visual"));

    id
  }

  /// Waits until every read ahead started ended: one worker runs what reaches it in order.
  fn wait_for_reads(&self) {
    self.pool.install(|| ());
  }
}

#[test]
fn reads_ahead_the_visuals_offline_objects_near_the_player_will_need_and_none_far_off() {
  let mut scene: Scene = Scene::new();
  let guard: ObjectId = scene.add(
    "guard",
    ClsId::AiStlS,
    Vec3::new(0.0, 0.0, 150.0),
    FixtureSkeletons::VISUAL,
  );
  let far: ObjectId = scene.add("far", ClsId::AiStlS, Vec3::new(0.0, 0.0, 900.0), "actors\\far");

  scene
    .game
    .world
    .objects
    .set_creature(guard, ObjectCreature { health: 1.0 });
  scene
    .game
    .world
    .objects
    .set_creature(far, ObjectCreature { health: 1.0 });
  scene.add("box", ClsId::SInvBox, Vec3::new(30.0, 0.0, 0.0), FixtureShells::CRATE);

  scene.game.read_ahead(1);
  assert_eq!(
    (scene.skeletons.count_reads(), scene.shells.count_reads()),
    (0, 0),
    "between scans"
  );

  scene.game.read_ahead(0);
  scene.wait_for_reads();

  let reads: (usize, usize) = (scene.skeletons.count_reads(), scene.shells.count_reads());
  let caches: &mut GameCaches = &mut scene.game.caches;

  assert_eq!(
    reads,
    (1, 2),
    "read once each, the rigid crate's skeleton then its bounds, and nothing for the stalker far off"
  );
  assert_eq!(
    (caches.get_body_models().count().0, caches.shells_mut().count_read()),
    (0, 0),
    "nothing needed yet"
  );
  assert!(caches.body_models_mut().find_or_read(FixtureSkeletons::VISUAL).is_ok());
  assert!(caches.shells_mut().find_or_read(FixtureShells::CRATE).is_ok());
  assert_eq!(
    (scene.skeletons.count_reads(), scene.shells.count_reads()),
    (1, 2),
    "nothing read again once needed"
  );
}
