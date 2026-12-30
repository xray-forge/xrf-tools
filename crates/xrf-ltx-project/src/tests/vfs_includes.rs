//! Include statements of a config read through a search.

use std::path::PathBuf;

use xrf_testing::GeneratedTree;
use xrf_vfs::{XrayLookupScope, XraySearch, XrayVfs};

use crate::project::LtxReadCounters;
use crate::source::LtxVfsSource;

fn mount_search(name: &str, files: &[(&str, &str)]) -> XraySearch {
  let root: PathBuf = GeneratedTree::fill(&format!("ltx_vfs_includes/{name}"), files).expect("config root");

  let mut vfs: XrayVfs = XrayVfs::new();

  vfs.mount_directory("", &root).expect("root mounts");

  XraySearch::new(vfs).with_search_path("root", XrayLookupScope::all())
}

#[test]
fn reads_include_statements_and_ignores_sections() {
  let search: XraySearch = mount_search(
    "statements",
    &[(
      "configs\\system.ltx",
      "#include \"first.ltx\"\n;commented\n#include \"second.ltx\"\n[ignored]\nvalue = 1\n",
    )],
  );

  let includes: Vec<String> = LtxVfsSource::new(search, &LtxReadCounters::default())
    .read_included("configs\\system.ltx")
    .expect("includes read");

  assert_eq!(includes, vec!["first.ltx", "second.ltx"]);
}

#[test]
fn answers_an_empty_list_for_a_config_including_nothing() {
  let search: XraySearch = mount_search("none", &[("configs\\system.ltx", "[section]\nvalue = 1\n")]);

  assert_eq!(
    LtxVfsSource::new(search, &LtxReadCounters::default())
      .read_included("configs\\system.ltx")
      .expect("includes read"),
    Vec::<String>::new()
  );
}

#[test]
fn a_config_outside_the_search_is_an_error() {
  let textures: XraySearch = mount_search("out_of_scope", &[("configs\\system.ltx", "[a]\n")])
    .with_prefix("textures")
    .expect("prefix is valid");

  assert!(
    LtxVfsSource::new(textures, &LtxReadCounters::default())
      .read_included("configs\\system.ltx")
      .is_err()
  );
}

#[test]
fn reads_include_statements_declared_after_sections() {
  // Sections first, then includes of files that inherit from them, as a modded tree's `npc_loadouts.ltx` has. Missing
  // these includes would make each named file an entry point.
  let search: XraySearch = mount_search(
    "trailing",
    &[(
      "configs\\system.ltx",
      "#include \"first.ltx\"\n[section]\nvalue = 1\n\n#include \"second.ltx\"\n",
    )],
  );

  assert_eq!(
    LtxVfsSource::new(search, &LtxReadCounters::default())
      .read_included("configs\\system.ltx")
      .expect("includes read"),
    vec!["first.ltx", "second.ltx"]
  );
}
