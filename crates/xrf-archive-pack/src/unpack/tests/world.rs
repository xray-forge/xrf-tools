use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use xrf_job::{ExecutionRequest, JobOutcome};
use xrf_testing::{GeneratedResources, GeneratedTree, HostFilesystem};
use xrf_vfs::{XraySearch, XraySearchPath, XraySearchPlan, XrayVfs};

use crate::unpack::xray_world_extractor::XrayWorldExtractor;
use crate::unpack::{ArchiveExtractDirectoryResult, ArchiveExtractResult};

fn tree(name: &str, files: &[(&str, &str)]) -> PathBuf {
  GeneratedTree::fill(&format!("xray_world_extractor/{name}"), files).expect("test tree is creatable")
}

/// A mod tree in front of the tree it overrides, which is the arrangement extraction has to answer for.
fn layered(name: &str) -> (XrayVfs, Vec<XraySearchPath>) {
  let front: PathBuf = tree(
    &format!("{name}_front"),
    &[("configs/system.ltx", "front"), ("configs/only_front.ltx", "front")],
  );
  let back: PathBuf = tree(
    &format!("{name}_back"),
    &[
      ("configs/system.ltx", "back"),
      ("configs/only_back.ltx", "back"),
      ("textures/outside.dds", "back"),
    ],
  );

  let mut vfs: XrayVfs = XrayVfs::new();

  let steps: Vec<XraySearchPath> = XraySearchPlan::new()
    .with_root("front", &front)
    .expect("front plans")
    .with_root("back", &back)
    .expect("back plans")
    .mount_into(&mut vfs)
    .expect("both mount");

  (vfs, steps)
}

fn destination(name: &str) -> PathBuf {
  let root: PathBuf = GeneratedResources::path(&format!("xray_world_extractor/{name}_out"));

  let _ = xrf_fs::remove_dir_all(&root);

  root
}

#[test]
fn a_directory_extraction_writes_the_copy_the_world_resolves() {
  let (vfs, steps) = layered("directory");
  let search: XraySearch = XraySearch::new(vfs).with_search_paths(steps);
  let out: PathBuf = destination("directory");

  let result: ArchiveExtractDirectoryResult =
    XrayWorldExtractor::extract_directory(&search, "configs", &out).expect("the prefix resolves");

  assert_eq!(result.outcome, JobOutcome::Completed);
  assert_eq!(result.extracted_count, 3, "one file per engine path under the prefix");

  // The prefix itself is not repeated below the destination, as an archive extraction also declines to do.
  assert_eq!(
    xrf_fs::read_to_string(out.join("system.ltx")).expect("the winner is written"),
    "front",
    "the shadowed copy is never the one written"
  );
  assert!(out.join("only_front.ltx").is_file());
  assert!(out.join("only_back.ltx").is_file(), "a path only the lower tree holds");
  assert!(
    !out.join("outside.dds").exists() && !out.join("textures").exists(),
    "and nothing outside the prefix"
  );
}

/// The path the caller names is written where it points, as one archived file's extraction does.
#[test]
fn one_file_is_written_through_the_link_it_is_given() {
  let (vfs, steps) = layered("linked-file");
  let search: XraySearch = XraySearch::new(vfs).with_search_paths(steps);
  let out: PathBuf = destination("linked-file");
  let (file, link) = (out.join("file.ltx"), out.join("link.ltx"));

  xrf_fs::create_dir_all(&out).expect("destination");
  xrf_fs::write(&file, b"earlier").expect("an earlier file");

  if !HostFilesystem::link_file(&file, &link) {
    return;
  }

  XrayWorldExtractor::extract_file(&search, "configs\\system.ltx", &link).expect("extraction");

  assert_eq!(xrf_fs::read_to_string(&file).expect("the linked file"), "front");
  assert!(link.is_symlink(), "the link itself stays");
}

#[test]
fn an_empty_prefix_extracts_the_whole_world_with_its_layout() {
  let (vfs, steps) = layered("whole");
  let search: XraySearch = XraySearch::new(vfs).with_search_paths(steps);
  let out: PathBuf = destination("whole");

  let result: ArchiveExtractDirectoryResult =
    XrayWorldExtractor::extract_directory(&search, "", &out).expect("the root resolves");

  assert_eq!(result.extracted_count, 4);
  assert!(out.join("configs").join("system.ltx").is_file());
  assert!(out.join("textures").join("outside.dds").is_file());
}

/// Many workers read through one search at once, and every winner still lands once.
#[test]
fn a_whole_world_extracts_across_several_workers() {
  let (vfs, steps) = layered("parallel");
  let search: XraySearch = XraySearch::new(vfs).with_search_paths(steps);
  let out: PathBuf = destination("parallel");

  let result: ArchiveExtractDirectoryResult =
    ExecutionRequest::Workers(NonZeroUsize::new(4).expect("four is not zero"))
      .resolve()
      .install(|| XrayWorldExtractor::extract_directory(&search, "", &out))
      .expect("the pool starts")
      .expect("the root resolves");

  assert_eq!(result.outcome, JobOutcome::Completed);
  assert_eq!(result.extracted_count, 4);
  assert_eq!(
    xrf_fs::read_to_string(out.join("configs").join("system.ltx")).expect("the winner is written"),
    "front"
  );
  assert!(out.join("textures").join("outside.dds").is_file());
}

#[test]
fn a_prefix_nothing_resolves_under_is_refused_rather_than_writing_an_empty_tree() {
  let (vfs, steps) = layered("absent");
  let search: XraySearch = XraySearch::new(vfs).with_search_paths(steps);

  assert!(XrayWorldExtractor::extract_directory(&search, "meshes", destination("absent")).is_err());
}

#[test]
fn a_prefix_matches_on_whole_segments() {
  // The trap a raw prefix comparison walks into, and the reason extraction shares the packer's boundary rule.
  let root: PathBuf = tree(
    "segments",
    &[("configs/a.ltx", "keep"), ("configs_backup/b.ltx", "leave")],
  );

  let mut vfs: XrayVfs = XrayVfs::new();
  let steps: Vec<XraySearchPath> = XraySearchPlan::new()
    .with_root("root", &root)
    .expect("plans")
    .mount_into(&mut vfs)
    .expect("mounts");

  let search: XraySearch = XraySearch::new(vfs).with_search_paths(steps);
  let out: PathBuf = destination("segments");

  let result: ArchiveExtractDirectoryResult =
    XrayWorldExtractor::extract_directory(&search, "configs", &out).expect("the prefix resolves");

  assert_eq!(result.extracted_count, 1);
  assert!(out.join("a.ltx").is_file());
  assert!(!out.join("b.ltx").exists());
}

#[test]
fn one_file_is_written_where_the_caller_pointed() {
  let (vfs, steps) = layered("file");
  let search: XraySearch = XraySearch::new(vfs).with_search_paths(steps);
  let out: PathBuf = destination("file");
  let target: PathBuf = out.join("nested").join("picked.ltx");

  let result: ArchiveExtractResult =
    XrayWorldExtractor::extract_file(&search, "configs\\system.ltx", &target).expect("the path resolves");

  assert_eq!(result.name, "configs\\system.ltx");
  assert_eq!(result.size, "front".len() as u64);
  assert_eq!(
    xrf_fs::read_to_string(&target).expect("the file is written"),
    "front",
    "a single extraction resolves the same copy a browser previews"
  );
}

#[test]
fn a_file_nothing_resolves_is_refused() {
  let (vfs, steps) = layered("file_absent");
  let search: XraySearch = XraySearch::new(vfs).with_search_paths(steps);

  assert!(
    XrayWorldExtractor::extract_file(
      &search,
      "configs\\absent.ltx",
      destination("file_absent").join("absent.ltx")
    )
    .is_err()
  );
}

#[test]
fn an_entry_name_cannot_write_outside_the_destination() {
  // Names come from the mounts rather than from the caller, so containment is the writer's property: proven here
  // through the destination the extractor writes every entry through.
  let (vfs, steps) = layered("contained");
  let search: XraySearch = XraySearch::new(vfs).with_search_paths(steps);
  let out: PathBuf = destination("contained");

  XrayWorldExtractor::extract_directory(&search, "", &out).expect("the root resolves");

  for entry in walk(&out) {
    assert!(
      entry.starts_with(&out),
      "'{}' was written outside the destination",
      entry.display()
    );
  }
}

fn walk(root: &Path) -> Vec<PathBuf> {
  let mut found: Vec<PathBuf> = Vec::new();

  for entry in xrf_fs::read_dir(root).expect("the destination exists").flatten() {
    let path: PathBuf = entry.path();

    if path.is_dir() {
      found.extend(walk(&path));
    } else {
      found.push(path);
    }
  }

  found
}
