//! The mounted tree's reads of a level's own files: its collision form from `levels\<name>\level.cform`, and its AI map
//! as the bytes `levels\<name>\level.ai` holds, or none for a level without one.

use std::path::PathBuf;

use xrf_chunk::ChunkWriter;
use xrf_game_state::fixtures::fixture_states::floor_geometry;
use xrf_level::{LevelCformFile, LevelCformGeometry, LevelCformHeader};
use xrf_testing::GeneratedTree;

use crate::host::game_file_system::GameFileSystem;

/// The bytes a map is written as, which no reader parses here.
const MAP: &[u8] = b"\x00\x01\x02 not a parsed map \xfe\xff";

/// The tree generated as `name` holding `files`, mounted.
fn mount(name: &str, files: &[(&str, &[u8])]) -> GameFileSystem {
  let root: PathBuf = GeneratedTree::fill(&format!("game/file-system-{name}"), files).expect("the tree is written");

  GameFileSystem::mount(&root).expect("the tree mounts")
}

#[test]
fn reads_no_ai_map_for_a_level_without_one() {
  let tree: GameFileSystem = mount("no-ai-map", &[("levels/first/level.cform", b"form")]);

  assert_eq!(tree.read_ai_map("first").expect("the tree reads"), None);
}

#[test]
fn reads_a_levels_ai_map_as_the_bytes_its_file_holds() {
  let tree: GameFileSystem = mount(
    "ai-map",
    &[
      ("levels/first/level.ai", MAP),
      ("levels/second/level.ai", b"another map"),
    ],
  );

  assert_eq!(tree.read_ai_map("first").expect("the tree reads"), Some(MAP.to_vec()));
}

#[test]
fn reads_a_levels_collision_from_its_own_directory_and_names_the_file_a_level_lacks() {
  let floor: LevelCformGeometry = floor_geometry();
  let mut form: ChunkWriter = ChunkWriter::new();

  LevelCformFile {
    header: LevelCformHeader::of(&floor).expect("the floor's header"),
  }
  .write_with_geometry(&floor, &mut form)
  .expect("the floor's collision form writes");

  let tree: GameFileSystem = mount(
    "collision",
    &[
      ("levels/first/level.cform", &form.into_bytes()),
      ("levels/second/level.ai", MAP),
    ],
  );

  assert_eq!(
    LevelCformFile::read_geometry_from_bytes(tree.read_collision("first").expect("the form reads"))
      .expect("the form parses")
      .get_faces()
      .len(),
    floor.get_faces().len()
  );

  let error: String = tree
    .read_collision("second")
    .expect_err("a level without a form")
    .to_string();

  assert!(
    error.contains("levels\\second") && error.contains(LevelCformFile::FILE_NAME),
    "{error}"
  );
}
