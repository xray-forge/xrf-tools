use std::path::PathBuf;

use xrf_testing::GeneratedTree;
use xrf_vfs::{XrayLookupScope, XraySearch, XrayVfs};

use crate::definition::SoundDefinitions;

#[test]
fn reads_the_files_of_the_sounds_at_any_depth_and_no_others() {
  let root: PathBuf = GeneratedTree::fill(
    "sound_definitions/layer",
    &[
      ("definitions/items.ltx", ""),
      ("definitions/sounds/presets.LTX", ""),
      ("definitions/sounds/notes.txt", ""),
      ("definitions/sounds/weapons/ak74.ltx", ""),
      ("definitions/sounds_old/ak74.ltx", ""),
    ],
  )
  .expect("the tree is written");
  let mut vfs: XrayVfs = XrayVfs::new();

  vfs.mount_directory("", &root).expect("the tree mounts");

  let search: XraySearch = XraySearch::new(vfs).with_search_path("root", XrayLookupScope::all());
  let paths: Vec<String> = SoundDefinitions::read_layer(&search)
    .expect("the files read")
    .files
    .into_iter()
    .map(|file| file.path)
    .collect();

  assert_eq!(
    paths,
    [
      "definitions\\sounds\\presets.ltx",
      "definitions\\sounds\\weapons\\ak74.ltx"
    ]
  );
}
