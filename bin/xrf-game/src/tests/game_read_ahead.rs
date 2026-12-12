//! Reads ahead on the game's pool the visuals objects near the player will need once online.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use xrf_game_body::HitBoxCache;
use xrf_game_body::fixtures::fixture_skeletons::FixtureSkeletons;
use xrf_game_collision::ShellCache;
use xrf_game_collision::fixtures::fixture_shells::FixtureShells;
use xrf_game_objects::{ObjectCreature, ObjectId, ObjectVisual};
use xrf_job::parallel::ThreadPool;
use xrf_job::testing::create_test_pool;
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::state::game_state::GameState;
use crate::tests::fixtures::{LEVEL, record, walking_state};

/// Upper bound for a wait on the pool, so a read ahead that never runs fails rather than hangs.
const WAIT: Duration = Duration::from_secs(10);

/// The walking test game with both caches reading ahead on a pool, through sources counting their reads.
struct Scene {
  game: GameState,
  skeletons: Arc<FixtureSkeletons>,
  shells: Arc<FixtureShells>,
}

impl Scene {
  fn new() -> Self {
    let pool: Arc<ThreadPool> = Arc::new(create_test_pool(2));
    let skeletons: Arc<FixtureSkeletons> = Arc::new(FixtureSkeletons::of_fixture());
    let shells: Arc<FixtureShells> = Arc::new(FixtureShells::of_fixture());
    let mut game: GameState = walking_state();

    game.static_data.hit_boxes =
      HitBoxCache::new(Arc::clone(&skeletons) as _, BTreeMap::new()).with_pool(Arc::clone(&pool));
    game.static_data.shells = ShellCache::new(Arc::clone(&shells) as _).with_pool(pool);

    Self {
      game,
      skeletons,
      shells,
    }
  }

  /// Adds an offline object `name` of `class` wearing `visual` at `position` on the played level.
  fn add(&mut self, (name, class): (&str, ClsId), position: Vec3, visual: &str) -> ObjectId {
    let objects = &mut self.game.world.objects;
    let id: ObjectId = objects
      .create(record(String::from(name), class, position, 900), Some(LEVEL))
      .expect("the object created");

    objects.set_visual(id, ObjectVisual::of_name(visual).expect("a visual"));

    id
  }

  /// Waits until both caches took the answers of their reads ahead: one hitbox set and one shell.
  fn wait_until_taken(&mut self) {
    let deadline: Instant = Instant::now() + WAIT;
    let statics = &mut self.game.static_data;

    loop {
      // Asking for nothing more takes the answers that came.
      statics.hit_boxes.read_ahead([]);
      statics.shells.read_ahead([]);

      if statics.hit_boxes.count().0 == 1 && statics.shells.count_read() == 1 {
        return;
      }

      assert!(Instant::now() < deadline, "the reads ahead never answered");
      thread::sleep(Duration::from_millis(1));
    }
  }
}

#[test]
fn reads_ahead_the_visuals_offline_objects_near_the_player_will_need_and_none_far_off() {
  let mut scene: Scene = Scene::new();
  let guard: ObjectId = scene.add(
    ("guard", ClsId::AiStlS),
    Vec3::new(0.0, 0.0, 150.0),
    FixtureSkeletons::VISUAL,
  );
  let far: ObjectId = scene.add(("far", ClsId::AiStlS), Vec3::new(0.0, 0.0, 900.0), "actors\\far");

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
  scene.add(("box", ClsId::SInvBox), Vec3::new(30.0, 0.0, 0.0), FixtureShells::CRATE);

  scene.game.read_ahead(1);
  assert_eq!(
    (scene.skeletons.count_reads(), scene.shells.count_reads()),
    (0, 0),
    "between scans"
  );

  scene.game.read_ahead(0);
  scene.wait_until_taken();

  let statics = &mut scene.game.static_data;

  assert!(statics.hit_boxes.find_or_read(FixtureSkeletons::VISUAL).is_ok());
  assert!(statics.shells.find_or_read(FixtureShells::CRATE).is_ok());
  assert_eq!(
    (scene.skeletons.count_reads(), scene.shells.count_reads()),
    (1, 2),
    "read once each, the rigid crate's skeleton then its bounds, and nothing for the stalker far off"
  );
}
