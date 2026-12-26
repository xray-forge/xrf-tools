//! Trees, searches, worlds and volume sets shared by the archives tests.

use std::path::PathBuf;

use xrf_archive_pack::{ArchivePackConfig, ArchivePackDirectory, ArchivePacker};
use xrf_testing::{GeneratedResources, GeneratedTree};
use xrf_vfs::{XrayRoots, XraySearch, XraySearchPath, XrayVfs};

use crate::browse::ArchiveWorld;

/// Creates a fresh tree for `case` that holds `files`.
pub(crate) fn tree(case: &str, files: &[(&str, &[u8])]) -> PathBuf {
  GeneratedTree::fill(&format!("archives/{case}"), files).expect("test tree is creatable")
}

/// Mounts a search over `roots`, as an open does.
pub(crate) fn search(roots: &XrayRoots) -> XraySearch {
  let mut vfs: XrayVfs = XrayVfs::new();
  let steps: Vec<XraySearchPath> = roots
    .to_search_plan()
    .expect("the roots plan")
    .mount_into(&mut vfs)
    .expect("the roots mount");

  XraySearch::new(vfs).with_search_paths(steps)
}

/// Lists the world of a search over `roots`.
pub(crate) fn world(roots: &XrayRoots) -> ArchiveWorld {
  let search: XraySearch = search(roots);

  ArchiveWorld::list(&search, search.clone())
}

/// Packs `files` into a volume set and returns the directory of its volumes.
pub(crate) fn volumes(case: &str, files: &[(&str, &[u8])]) -> PathBuf {
  let source: PathBuf = tree(&format!("{case}/gamedata"), files);
  let destination: PathBuf = GeneratedResources::path(&format!("archives/{case}/db"));
  let mut config: ArchivePackConfig = ArchivePackConfig::new(&source, &destination, "gamedata");

  let _ = xrf_fs::remove_dir_all(&destination);

  config.include_directories = vec![ArchivePackDirectory {
    is_recursive: true,
    path: String::new(),
  }];
  config.is_with_skip_list = false;

  ArchivePacker::pack(&config).expect("the tree packs");

  destination
}
