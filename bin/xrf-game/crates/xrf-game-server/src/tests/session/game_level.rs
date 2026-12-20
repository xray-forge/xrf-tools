//! A played level opened from a tree the test writes, and the session parts built from it: one cache of the level's
//! visuals, which bodies, shells and the level's drawn source all read through.

use std::path::PathBuf;
use std::sync::Arc;

use xrf_game_movement::MovementCamera;
use xrf_gamemtl::GameMtlFile;
use xrf_job::parallel::ThreadPool;
use xrf_job::testing::create_test_pool;
use xrf_level_source::{LevelSpawnVisualsPart, SpawnVisuals};
use xrf_math::glam::Vec3;
use xrf_physics::PhysicsWorld;
use xrf_session::SessionId;
use xrf_testing::GeneratedTree;

use crate::fixtures::fixture_saves::test_build;
use crate::host::game_configs::GameConfigs;
use crate::host::game_file_system::GameFileSystem;
use crate::host::game_host::GameHost;
use crate::level::game_level::GameLevel;
use crate::session::game_session_parts::GameSessionParts;
use crate::tests::session::fixtures::{geometry_bytes, level_bytes};

/// Name of the tree's one level.
const LEVEL_NAME: &str = "field";

/// A visual the tree does not hold.
const MISSING_VISUAL: &str = "dynamics\\missing";

/// A host of a tree holding the one level, under `name`, mounted as a run mounts one, keeping no collision.
fn mount_host(name: &str) -> GameHost {
  let root: PathBuf = GeneratedTree::fill(
    &format!("game/level-{name}/tree"),
    &[
      ("configs/system.ltx", Vec::new()),
      (format!("levels\\{LEVEL_NAME}\\level").as_str(), level_bytes()),
      (format!("levels\\{LEVEL_NAME}\\level.geom").as_str(), geometry_bytes()),
    ],
  )
  .expect("the tree is written");

  let tree: GameFileSystem = GameFileSystem::mount(&root).expect("the tree mounts");
  let configs: GameConfigs = tree.open_configs().expect("the configs open");

  GameHost::new(tree, configs, GameMtlFile::new(Vec::new(), Vec::new()))
}

#[test]
fn opens_a_level_with_no_start_above_the_origin() {
  let host: GameHost = mount_host("start");
  let tree: &GameFileSystem = host.get_file_system();
  let pool: ThreadPool = create_test_pool(1);

  assert_eq!(GameLevel::list_levels(tree).expect("the levels list"), vec![LEVEL_NAME]);

  let level: GameLevel = GameLevel::open(&host, LEVEL_NAME, &pool).expect("the level opens");
  let camera: MovementCamera =
    GameSessionParts::of_level(&level, PhysicsWorld::new().expect("a world"), tree, test_build()).camera;

  assert_eq!(
    camera,
    MovementCamera::looking_at(Vec3::Y * 2.0, Vec3::new(0.0, 2.0, 1.0))
  );
  assert!(
    GameLevel::open(&host, "elsewhere", &pool).is_err(),
    "a level the tree lacks does not open"
  );
}

#[test]
fn reads_bodies_and_shells_through_the_levels_one_visuals_cache() {
  let host: GameHost = mount_host("visuals");
  let tree: &GameFileSystem = host.get_file_system();
  let pool: ThreadPool = create_test_pool(1);
  let level: GameLevel = GameLevel::open(&host, LEVEL_NAME, &pool).expect("the level opens");
  let parts: GameSessionParts =
    GameSessionParts::of_level(&level, PhysicsWorld::new().expect("a world"), tree, test_build());

  assert!(level.get_snapshot().parts.get::<LevelSpawnVisualsPart>().is_none());
  assert!(parts.visuals.skeletons.read_skeleton(MISSING_VISUAL).is_err());

  let read: Arc<SpawnVisuals> = level
    .get_snapshot()
    .parts
    .get::<LevelSpawnVisualsPart>()
    .expect("a body's read builds the level's visuals");

  assert!(parts.visuals.shells.read_bounds(MISSING_VISUAL).is_err());
  // The level's drawn source reads its visuals as this does.
  LevelSpawnVisualsPart::with_reader(
    level.get_snapshot(),
    &tree.search().expect("the tree searches"),
    |visuals| visuals.read_bounds(MISSING_VISUAL),
  )
  .expect_err("the visual is missing");

  assert!(Arc::ptr_eq(
    &read,
    &level
      .get_snapshot()
      .parts
      .get::<LevelSpawnVisualsPart>()
      .expect("the visuals are kept")
  ));
}

// A level opened again while something holds the first opening shares its session, as the world's scene of it does;
// once nothing holds it, it reads afresh.
#[test]
fn shares_the_session_of_a_level_still_held() {
  let host: GameHost = mount_host("shared");
  let pool: ThreadPool = create_test_pool(1);
  let first: GameLevel = GameLevel::open(&host, LEVEL_NAME, &pool).expect("the level opens");
  let again: GameLevel = GameLevel::open(&host, LEVEL_NAME, &pool).expect("the level opens again");

  assert!(Arc::ptr_eq(first.get_snapshot(), again.get_snapshot()));

  let session: SessionId = first.get_snapshot().session_id;

  drop((first, again));

  let afresh: GameLevel = GameLevel::open(&host, LEVEL_NAME, &pool).expect("the level opens afresh");

  assert_ne!(afresh.get_snapshot().session_id, session);
}
