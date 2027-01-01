use std::path::PathBuf;
use std::sync::Arc;

use xray_level::LevelFogVolFile;
use xrf_error::XrfResult;
use xrf_material_xray_import::fixtures::FixtureTree;
use xrf_session::{SessionId, SessionSnapshot};
use xrf_vfs::XrayRoots;

use crate::fixtures::{mount_search, new_selected_level};
use crate::level::SelectedLevel;
use crate::parts::{LevelPlacements, LevelPlacementsPart};

#[test]
fn keeps_the_files_that_do_not_read_apart_from_those_that_are_not_there() -> XrfResult {
  let tree: FixtureTree = FixtureTree::new("level_placements_unreadable");

  let directory: PathBuf = tree.root().join("levels/fixture");

  xrf_fs::create_dir_all(&directory)?;
  xrf_fs::write(directory.join(LevelFogVolFile::FILE_NAME), [1])?;

  let level: SessionSnapshot<SelectedLevel> =
    SessionSnapshot::new(SessionId::generate(), new_selected_level(XrayRoots::default()));
  let placements: Arc<LevelPlacements> = LevelPlacementsPart::get(&level, &mount_search(&tree));
  let [file] = placements.unreadable.as_slice() else {
    panic!("one file does not read, not {:?}", placements.unreadable);
  };

  assert_eq!(file.name, LevelFogVolFile::FILE_NAME);
  assert!(file.reason.contains("level.fog_vol"), "{}", file.reason);
  assert!(placements.fog_volumes.is_none() && placements.env_modifiers.is_none());

  Ok(())
}
