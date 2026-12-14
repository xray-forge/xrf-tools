//! A played level opened from a tree the test writes, and the session parts built from it: one cache of the level's
//! visuals, which bodies, shells and the level's drawn source all read through.

use std::path::PathBuf;
use std::sync::Arc;

use xrf_chunk::ChunkWriter;
use xrf_game_movement::MovementCamera;
use xrf_job::parallel::ThreadPool;
use xrf_job::testing::create_test_pool;
use xrf_level::{LevelGeomFile, LevelHeaderChunk, LevelShadersChunk, LevelVisualsChunk};
use xrf_level_source::{LevelSpawnVisualsPart, SpawnVisuals};
use xrf_math::glam::Vec3;
use xrf_testing::GeneratedTree;

use crate::fixtures::fixture_states::test_build;
use crate::host::game_file_system::GameFileSystem;
use crate::level::game_level::GameLevel;
use crate::session::game_session_parts::GameSessionParts;

/// Name of the tree's one level.
const LEVEL_NAME: &str = "field";

/// A visual the tree does not hold.
const MISSING_VISUAL: &str = "dynamics\\missing";

/// The smallest `level` a read takes: a header, a shader table of one entry and an empty run of visuals.
fn level_bytes() -> Vec<u8> {
  let mut bytes: Vec<u8> = Vec::new();
  let mut shaders: Vec<u8> = 1u32.to_le_bytes().to_vec();

  shaders.extend_from_slice(b"def_shaders\\def_vertex/prop\\prop_fence\0");
  ChunkWriter::write_framed(&mut bytes, LevelHeaderChunk::CHUNK_ID, &[14, 0, 1, 0]).expect("the header is written");
  ChunkWriter::write_framed(&mut bytes, LevelShadersChunk::CHUNK_ID, &shaders).expect("the shaders are written");
  ChunkWriter::write_framed(&mut bytes, LevelVisualsChunk::CHUNK_ID, &[]).expect("the visuals are written");

  bytes
}

/// The smallest `level.geom`: no vertex buffers and no index buffers.
fn geometry_bytes() -> Vec<u8> {
  let mut bytes: Vec<u8> = Vec::new();

  ChunkWriter::write_framed(&mut bytes, LevelGeomFile::VERTEX_BUFFERS_CHUNK_ID, &0u32.to_le_bytes())
    .expect("the vertex buffers are written");
  ChunkWriter::write_framed(&mut bytes, LevelGeomFile::INDEX_BUFFERS_CHUNK_ID, &0u32.to_le_bytes())
    .expect("the index buffers are written");

  bytes
}

/// A tree holding the one level, under `name`, mounted as a run mounts one.
fn mount_tree(name: &str) -> GameFileSystem {
  let root: PathBuf = GeneratedTree::fill(
    &format!("game/level-{name}/tree"),
    &[
      (format!("levels\\{LEVEL_NAME}\\level").as_str(), level_bytes()),
      (format!("levels\\{LEVEL_NAME}\\level.geom").as_str(), geometry_bytes()),
    ],
  )
  .expect("the tree is written");

  GameFileSystem::mount(&root).expect("the tree mounts")
}

#[test]
fn opens_a_level_with_no_start_above_the_origin() {
  let tree: GameFileSystem = mount_tree("start");
  let pool: ThreadPool = create_test_pool(1);

  assert_eq!(
    GameLevel::list_levels(&tree).expect("the levels list"),
    vec![LEVEL_NAME]
  );

  let level: GameLevel = GameLevel::open(&tree, LEVEL_NAME, &pool).expect("the level opens");
  let camera: MovementCamera = GameSessionParts::of_level(&level, &tree, test_build()).camera;

  assert_eq!(
    camera,
    MovementCamera::looking_at(Vec3::Y * 2.0, Vec3::new(0.0, 2.0, 1.0))
  );
  assert!(
    GameLevel::open(&tree, "elsewhere", &pool).is_err(),
    "a level the tree lacks does not open"
  );
}

#[test]
fn reads_bodies_and_shells_through_the_levels_one_visuals_cache() {
  let tree: GameFileSystem = mount_tree("visuals");
  let pool: ThreadPool = create_test_pool(1);
  let level: GameLevel = GameLevel::open(&tree, LEVEL_NAME, &pool).expect("the level opens");
  let parts: GameSessionParts = GameSessionParts::of_level(&level, &tree, test_build());

  assert!(level.get_snapshot().parts.get::<LevelSpawnVisualsPart>().is_none());
  assert!(parts.skeletons.read_skeleton(MISSING_VISUAL).is_err());

  let read: Arc<SpawnVisuals> = level
    .get_snapshot()
    .parts
    .get::<LevelSpawnVisualsPart>()
    .expect("a body's read builds the level's visuals");

  assert!(parts.shells.read_bounds(MISSING_VISUAL).is_err());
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
