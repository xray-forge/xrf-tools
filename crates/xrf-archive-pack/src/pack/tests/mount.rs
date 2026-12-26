//! Tests that packed volumes mount and read back.

use std::path::{Path, PathBuf};

use xrf_archive::ArchiveProject;
use xrf_vfs::{XrayMountMode, XrayRoots, XraySearch, XraySearchPath, XrayVfs};

use crate::pack::config::ArchivePackHeader;
use crate::pack::tests::fixtures::{BINARY, CONFIG, empty_destination, open, pack, pack_volume, read, read_mounted};

#[test]
fn opening_one_volume_opens_only_that_volume() {
  let scope: &str = "opening_one_volume_opens_only_that_volume";
  let destination: PathBuf = empty_destination(scope);

  let first: PathBuf = pack_volume(scope, "first", &[("configs\\first.ltx", CONFIG)], |_| {});
  let second: PathBuf = pack_volume(scope, "second", &[("configs\\second.ltx", CONFIG)], |_| {});

  assert_ne!(first, second, "the two volumes share a directory");
  assert_eq!(open(&destination).list_archives().len(), 2, "the directory holds both");

  let project: ArchiveProject = open(&first);

  assert_eq!(project.list_archives().len(), 1);
  assert_eq!(project.list_archives()[0].path, first);

  // The parent directory as a root would reach the sibling volume too.
  assert_eq!(project.get_root(), first);

  assert_eq!(read(&project, "configs\\first.ltx"), CONFIG);
  assert!(
    project.find_file("configs\\second.ltx").is_none(),
    "the sibling volume's entries stay out of a project opened from one file"
  );
}

#[test]
fn a_named_volume_is_searched_as_a_root() {
  // The root of a single-volume project is the volume file, not a directory.
  let scope: &str = "a_named_volume_is_searched_as_a_root";

  empty_destination(scope);

  let first: PathBuf = pack_volume(scope, "first", &[("configs\\first.ltx", CONFIG)], |_| {});
  let sibling: PathBuf = pack_volume(scope, "second", &[("configs\\second.ltx", CONFIG)], |_| {});

  fn find(root: &Path, logical_path: &str) -> bool {
    let mut vfs: XrayVfs = XrayVfs::new();
    let steps: Vec<XraySearchPath> = XrayRoots::one(root.to_path_buf(), XrayMountMode::Auto)
      .to_search_plan()
      .expect("roots plan")
      .mount_into(&mut vfs)
      .expect("plan mounts");

    XraySearch::new(vfs)
      .with_search_paths(steps)
      .find(logical_path)
      .expect("lookup succeeds")
      .is_some()
  }

  assert!(find(&first, "configs\\first.ltx"), "its own entry is found");
  assert!(
    !find(&first, "configs\\second.ltx"),
    "the volume beside it is not searched"
  );

  // The directory holding both volumes is a wider root.
  assert!(find(sibling.parent().expect("volume parent"), "configs\\second.ltx"));
}

#[test]
fn a_volume_in_a_subdirectory_is_read_through_the_project_root() {
  // A project finds volumes recursively, so mounting its root must reach the ones in subdirectories too.
  let scope: &str = "a_volume_in_a_subdirectory_is_read_through_the_project_root";
  let destination: PathBuf = empty_destination(scope);

  pack_volume(scope, "shaders", &[("shaders\\r1\\clouds.vs", CONFIG)], |_| {});

  // Moved into a subdirectory, as an installation stores `db\textures\textures.db0`.
  let packed: PathBuf = pack_volume(scope, "textures", &[("textures\\act.dds", BINARY)], |_| {});
  let nested: PathBuf = destination.join("textures");

  xrf_fs::create_dir_all(&nested).expect("volume subdirectory");
  xrf_fs::rename(&packed, nested.join(packed.file_name().expect("volume name"))).expect("volume moves");

  let project: ArchiveProject = open(&destination);

  assert_eq!(project.list_archives().len(), 2, "both volumes belong to the project");
  assert_eq!(project.get_root(), destination);

  for name in ["shaders\\r1\\clouds.vs", "textures\\act.dds"] {
    let mounted: Vec<u8> = read_mounted(project.get_root(), name)
      .unwrap_or_else(|| panic!("'{name}' is listed by the project, so it must resolve through its root"));

    assert_eq!(
      mounted,
      read(&project, name),
      "'{name}' reads the same bytes through the root and through the project"
    );
  }
}

#[test]
fn packs_a_tree_the_reader_reads_back() {
  let files: [(&str, &[u8]); 3] = [
    ("configs\\system.ltx", CONFIG),
    ("configs\\weapons\\w_ak74.ltx", CONFIG),
    ("textures\\wall.dds", BINARY),
  ];
  let (result, destination) = pack("packs_a_tree_the_reader_reads_back", &files, |_| {});
  let project: ArchiveProject = open(&destination);

  assert_eq!(result.files_total, 3);
  assert_eq!(result.volumes.len(), 1);

  for (name, contents) in files {
    assert_eq!(read(&project, name), contents, "'{name}' reads back unchanged");
  }
}

#[test]
fn carries_the_header_the_engine_mounts_by() {
  let (_, destination) = pack(
    "carries_the_header_the_engine_mounts_by",
    &[("configs\\system.ltx", CONFIG)],
    |config| {
      config.volume_settings.header = Some(ArchivePackHeader::default());
    },
  );
  let project: ArchiveProject = open(&destination);

  // The reader takes this path from the header, so it proves the header was written.
  assert_eq!(project.list_archives()[0].output_root_path, Path::new("gamedata\\"));
  assert_eq!(project.list_archives()[0].mount_prefix, "gamedata\\");
}
