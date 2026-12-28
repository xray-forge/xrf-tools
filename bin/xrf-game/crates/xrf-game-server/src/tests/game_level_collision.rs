//! Cache of a level's collision: built once, restored, and rebuilt when the cached level is refused.

use std::path::PathBuf;

use xray_chunk::ChunkWriter;
use xray_gamemtl::GameMtlFile;
use xray_level::{LevelCformFace, LevelCformFile, LevelCformGeometry, LevelCformHeader};
use xrf_cache::{AppCache, AppCacheStats};
use xrf_collections::BTreeMap;
use xrf_game_state::fixtures::fixture_states::floor_geometry;
use xrf_hash::ContentKey;
use xrf_level_source::LevelCollisionForm;
use xrf_math::{Aabb, Vector3d};
use xrf_physics::PhysicsLevel;
use xrf_testing::GeneratedTree;

use crate::host::game_configs::GameConfigs;
use crate::host::game_file_system::GameFileSystem;
use crate::host::game_host::GameHost;
use crate::session::game_level_loader::GameLevelLoader;

fn create_floor(half: f32) -> LevelCformGeometry {
  let corner = |x: f32, z: f32| Vector3d::new(x, 0.0, z);
  let face = |vertices: [u32; 3]| LevelCformFace {
    vertices,
    material: 0,
    is_shadow_suppressed: false,
    is_wallmark_suppressed: false,
    sector: 0,
  };

  LevelCformGeometry::new(
    vec![
      corner(-half, -half),
      corner(-half, half),
      corner(half, half),
      corner(half, -half),
    ],
    vec![face([0, 1, 2]), face([0, 2, 3])],
  )
  .expect("a valid floor")
}

fn read_bounds(host: &GameHost, form: &LevelCollisionForm) -> Option<Aabb> {
  GameLevelLoader::build_world(host, form, "first")
    .expect("the level's physics build")
    .get_level_bounds()
}

#[test]
fn keeps_a_levels_collision_restores_what_is_kept_and_builds_over_what_is_refused() {
  let floor: LevelCformGeometry = floor_geometry();
  let mut form: ChunkWriter = ChunkWriter::new();

  LevelCformFile {
    header: LevelCformHeader::of(&floor).expect("the floor's header"),
  }
  .write_with_geometry(&floor, &mut form)
  .expect("the floor's collision form writes");

  let form: LevelCollisionForm = LevelCollisionForm {
    key: ContentKey::of(&form.into_bytes()),
    geometry: floor,
  };
  let root: PathBuf =
    GeneratedTree::fill("game/level-collision", &[("configs/system.ltx", &[][..])]).expect("the tree is written");
  let caches: GeneratedTree = GeneratedTree::create("game/level-collision-caches").expect("the caches are cleared");
  let tree: GameFileSystem = GameFileSystem::mount(&root).expect("the tree mounts");
  let configs: GameConfigs = tree.open_configs().expect("the configs open");
  let materials: GameMtlFile = GameMtlFile::new(Vec::new(), Vec::new());
  let cache: AppCache = AppCache::new(caches.get_root().to_path_buf());
  let host: GameHost = GameHost::new(tree, configs, materials.clone())
    .with_derived_data(Some(cache.open_derived_data(GameLevelLoader::COLLISION_STORE)));
  let built: Option<Aabb> = read_bounds(&host, &form);
  let kept: Vec<PathBuf> = xrf_fs::read_dir(caches.get_root().join(GameLevelLoader::COLLISION_STORE))
    .expect("the cache is made")
    .map(|entry| entry.expect("an entry").path())
    .collect();
  let [entry] = kept.as_slice() else {
    panic!("one entry kept: {kept:?}");
  };

  // A smaller floor cached under the form's fingerprint shows that the cache is read.
  let small: PhysicsLevel = PhysicsLevel::of_cform(&create_floor(10.0), &materials).expect("the small floor builds");

  xrf_fs::write(
    entry,
    small
      .save_state(&PhysicsLevel::fingerprint(&form.key, &materials))
      .expect("the small floor saves"),
  )
  .expect("the entry is replaced");

  assert_eq!(read_bounds(&host, &form).map(|bounds| bounds.max.x), Some(10.0));

  xrf_fs::write(entry, b"not a kept level").expect("the entry is replaced");

  assert_eq!(read_bounds(&host, &form), built, "built again from the form");
  assert_eq!(read_bounds(&host, &form), built, "restored from what was built again");
  assert_ne!(xrf_fs::read(entry).expect("the entry is kept"), b"not a kept level");

  let stats: BTreeMap<String, AppCacheStats> = cache.get_stats();
  let counted: &AppCacheStats = &stats[GameLevelLoader::COLLISION_STORE];

  assert_eq!(
    (counted.hits, counted.refused, counted.misses, counted.writes),
    (2, 1, 1, 2)
  );
}
