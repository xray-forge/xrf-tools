//! Cache of a level's navigation mesh: built once, restored, and rebuilt when the cached mesh is refused.

use std::path::PathBuf;
use std::sync::Arc;

use uuid::Uuid;
use xray_chunk::ChunkWriter;
use xray_gamemtl::GameMtlFile;
use xray_level::{LevelAiFile, LevelAiHeader, LevelAiNode, LevelAiNodes, LevelAiVersion};
use xrf_cache::{AppCache, AppCacheStats};
use xrf_collections::BTreeMap;
use xrf_game_state::GameLevelMap;
use xrf_math::{Aabb, Vector3d};
use xrf_navigation_mesh::NavigationMesh;
use xrf_testing::GeneratedTree;

use crate::host::game_configs::GameConfigs;
use crate::host::game_file_system::GameFileSystem;
use crate::host::game_host::GameHost;
use crate::session::game_level_loader::GameLevelLoader;

/// Writes the AI map of two cells side by side, the second one linked to `link`.
fn write_map(link: u32) -> Vec<u8> {
  const NO_LINK: u32 = (1 << 23) - 1;
  let node = |column: u32, links: [u32; 4]| LevelAiNode {
    links,
    high_cover: [0; 4],
    low_cover: [0; 4],
    plane: Vector3d::new(0.0, 1.0, 0.0).to_compressed_normal(),
    packed_xz: column,
    packed_y: 0,
    light: 0,
  };
  let nodes: Vec<LevelAiNode> = vec![
    node(0, [NO_LINK, NO_LINK, 1, NO_LINK]),
    node(1, [link, NO_LINK, NO_LINK, NO_LINK]),
  ];
  let file: LevelAiFile = LevelAiFile {
    header: LevelAiHeader {
      version: LevelAiVersion::CsCop as u32,
      count: 2,
      size: 1.0,
      size_y: 1.0,
      bounds: Aabb {
        min: Vector3d::ZERO,
        max: Vector3d::new(1.0, 1.0, 0.0),
      },
      guid: Uuid::nil(),
    },
  };
  let mut writer: ChunkWriter = ChunkWriter::new();

  LevelAiNodes::from_nodes(LevelAiVersion::CsCop, &nodes)
    .and_then(|nodes| file.write(&nodes, &mut writer))
    .expect("the map writes");
  writer.into_bytes()
}

#[test]
fn keeps_a_levels_navigation_mesh_and_builds_over_what_is_refused() {
  let root: PathBuf = GeneratedTree::fill(
    "game/level-navigation",
    &[
      ("configs/system.ltx", &[][..]),
      ("levels/first/level.ai", &write_map(0)),
      ("levels/broken/level.ai", &write_map(1)),
    ],
  )
  .expect("the tree is written");
  let caches: GeneratedTree = GeneratedTree::create("game/level-navigation-caches").expect("the caches are cleared");
  let tree: GameFileSystem = GameFileSystem::mount(&root).expect("the tree mounts");
  let configs: GameConfigs = tree.open_configs().expect("the configs open");
  let cache: AppCache = AppCache::new(caches.get_root().to_path_buf());
  let host: GameHost = GameHost::new(tree, configs, GameMtlFile::new(Vec::new(), Vec::new()))
    .with_derived_data(Some(cache.open_derived_data(GameLevelLoader::LEVEL_STORE)));
  let read = || -> Arc<NavigationMesh> {
    let map: GameLevelMap = GameLevelLoader::read_map(&host, "first").expect("the map reads");

    assert!(map.grid.is_some());

    map.mesh.expect("a mesh")
  };
  let built: Arc<NavigationMesh> = read();
  let kept: Vec<PathBuf> = xrf_fs::read_dir(caches.get_root().join(GameLevelLoader::LEVEL_STORE))
    .expect("the cache is made")
    .map(|entry| entry.expect("an entry").path())
    .collect();
  let [entry] = kept.as_slice() else {
    panic!("one entry kept: {kept:?}");
  };

  assert_eq!(built.get_polygon_count(), 1);
  assert_eq!(read(), built, "restored");

  xrf_fs::write(entry, b"not a kept mesh").expect("the entry is replaced");

  assert_eq!(read(), built, "built again from the map");
  assert_eq!(read(), built, "restored from what was built again");

  let stats: BTreeMap<String, AppCacheStats> = cache.get_stats();
  let counted: &AppCacheStats = &stats[GameLevelLoader::LEVEL_STORE];

  assert_eq!(
    (counted.hits, counted.refused, counted.misses, counted.writes),
    (2, 1, 1, 2)
  );

  // The second cell is linked to itself.
  let refusal: String = GameLevelLoader::read_map(&host, "broken")
    .expect_err("a map with a link to no neighbour")
    .to_string();

  assert!(
    refusal.contains("level.ai") && refusal.contains("not beside it"),
    "{refusal}"
  );
}
