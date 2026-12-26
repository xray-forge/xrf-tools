//! Source trees, packed sets, and assertions for the pack tests.

use std::path::{Path, PathBuf};

use xrf_archive::{ArchiveFileDescriptor, ArchiveProject};
use xrf_fs::format_path;
use xrf_testing::{GeneratedResources, GeneratedTree};
use xrf_vfs::{XrayAsset, XrayMountMode, XrayRoots, XraySearch, XraySearchPath, XrayVfs};

use crate::pack::config::{ArchivePackConfig, ArchivePackDirectory};
use crate::pack::{ArchivePackResult, ArchivePacker};

/// Configuration text long enough to be stored compressed.
pub(crate) const CONFIG: &[u8] =
  b"[section]\nvalue = 1\nvalue = 1\nvalue = 1\nvalue = 1\nvalue = 1\nvalue = 1\nvalue = 1\n";

/// Bytes that do not compress, standing in for a texture or a mesh.
pub(crate) const BINARY: &[u8] = &[0x44, 0x44, 0x53, 0x20, 0x01, 0x02, 0x03, 0xfe, 0xff, 0x00];

/// Creates a source tree in the scratch directory of `scope` and returns its root.
pub(crate) fn create_source(scope: &str, files: &[(&str, &[u8])]) -> PathBuf {
  GeneratedTree::fill(&format!("{scope}/gamedata"), files).expect("source directory")
}

/// Creates a source tree and returns the configuration packing it, with its destination.
pub(crate) fn create_config(scope: &str, files: &[(&str, &[u8])]) -> (ArchivePackConfig, PathBuf) {
  let source: PathBuf = create_source(scope, files);
  let destination: PathBuf = GeneratedResources::path(&format!("{scope}/db"));

  let _ = xrf_fs::remove_dir_all(&destination);

  let mut config: ArchivePackConfig = ArchivePackConfig::new(&source, &destination, "packed");

  config.include_directories = vec![ArchivePackDirectory {
    path: String::new(),
    is_recursive: true,
  }];

  (config, destination)
}

/// Returns the destination of `scope`, emptied of the volumes of an earlier run.
pub(crate) fn empty_destination(scope: &str) -> PathBuf {
  let destination: PathBuf = GeneratedResources::path(&format!("{scope}/db"));

  let _ = xrf_fs::remove_dir_all(&destination);

  destination
}

/// Packs `files` into a volume named `name` beside the other volumes of `scope`, and returns its path.
pub(crate) fn pack_volume(
  scope: &str,
  name: &str,
  files: &[(&str, &[u8])],
  configure: impl FnOnce(&mut ArchivePackConfig),
) -> PathBuf {
  let source: PathBuf = create_source(&format!("{scope}/{name}"), files);
  let mut config: ArchivePackConfig =
    ArchivePackConfig::new(&source, GeneratedResources::path(&format!("{scope}/db")), name);

  configure(&mut config);

  let result: ArchivePackResult = ArchivePacker::pack(&config).expect("source tree packs");

  result.volumes.first().expect("one volume written").clone()
}

/// Mounts the volumes under `root`.
pub(crate) fn mount(root: &Path, mode: XrayMountMode) -> XraySearch {
  let mut vfs: XrayVfs = XrayVfs::new();
  let steps: Vec<XraySearchPath> = XrayRoots::one(root.to_path_buf(), mode)
    .to_search_plan()
    .expect("roots plan")
    .mount_into(&mut vfs)
    .expect("plan mounts");

  XraySearch::new(vfs).with_search_paths(steps)
}

/// Reads `logical_path` from the volumes mounted under `root`, or returns `None` when it is missing.
pub(crate) fn read_mounted(root: &Path, logical_path: &str) -> Option<Vec<u8>> {
  let search: XraySearch = mount(root, XrayMountMode::Volumes);
  let asset: XrayAsset = search.find(logical_path).expect("lookup succeeds")?;

  Some(search.read_asset(&asset).expect("asset reads"))
}

/// Packs a new source tree and returns the result with its destination.
pub(crate) fn pack(
  scope: &str,
  files: &[(&str, &[u8])],
  configure: impl FnOnce(&mut ArchivePackConfig),
) -> (ArchivePackResult, PathBuf) {
  let (mut config, destination) = create_config(scope, files);

  configure(&mut config);

  let result: ArchivePackResult = ArchivePacker::pack(&config).expect("source tree packs");

  (result, destination)
}

pub(crate) fn open(destination: &Path) -> ArchiveProject {
  ArchiveProject::new(destination).expect("written archive opens")
}

pub(crate) fn read(project: &ArchiveProject, name: &str) -> Vec<u8> {
  project
    .read_file_bytes(name)
    .unwrap_or_else(|error| panic!("archive holds '{name}': {error}"))
}

/// Asserts that every volume file is within the cap.
pub(crate) fn assert_volumes_within(result: &ArchivePackResult, max_volume_size: u64) {
  for volume in &result.volumes {
    let length: u64 = xrf_fs::metadata(volume).expect("volume metadata").len();

    assert!(
      length <= max_volume_size,
      "'{}' is {length} bytes, past the configured maximum of {max_volume_size}",
      format_path(volume)
    );
  }
}

/// Returns files of one size with distinct payloads, because identical ones would share one payload.
pub(crate) fn distinct_files(count: u8, extension: &str, size: usize) -> Vec<(String, Vec<u8>)> {
  (0..count)
    .map(|index| (format!("textures\\tile_{index}.{extension}"), vec![b'a' + index; size]))
    .collect()
}

pub(crate) fn borrow_files(files: &[(String, Vec<u8>)]) -> Vec<(&str, &[u8])> {
  files
    .iter()
    .map(|(name, contents)| (name.as_str(), contents.as_slice()))
    .collect()
}

pub(crate) fn descriptor<'p>(project: &'p ArchiveProject, name: &str) -> &'p ArchiveFileDescriptor {
  project
    .find_file(name)
    .unwrap_or_else(|| panic!("archive lists '{name}'"))
}

/// Asserts that the named entries share one payload of one volume, and returns its descriptor.
pub(crate) fn assert_one_payload<'p>(project: &'p ArchiveProject, names: &[&str]) -> &'p ArchiveFileDescriptor {
  let (first, rest) = names.split_first().expect("at least one name");
  let canonical: &ArchiveFileDescriptor = descriptor(project, first);

  for name in rest {
    let entry: &ArchiveFileDescriptor = descriptor(project, name);

    assert_eq!(
      (
        entry.volume,
        entry.offset,
        entry.size_compressed,
        entry.size_real,
        entry.crc
      ),
      (
        canonical.volume,
        canonical.offset,
        canonical.size_compressed,
        canonical.size_real,
        canonical.crc
      ),
      "'{name}' shares the payload of '{first}'"
    );
  }

  canonical
}
