//! Loose trees and volume sets for the patch tests, in scratch directories.

use std::path::{Path, PathBuf};

use xrf_archive::ArchiveProject;
use xrf_testing::{GeneratedResources, GeneratedTree};

use crate::pack::config::{ArchivePackConfig, ArchivePackHeader, ArchivePackHeaderEntry};
use crate::pack::{ArchivePackResult, ArchivePacker};
use crate::patch::compare::ArchivePatchChange;
use crate::patch::config::ArchivePatchConfig;
use crate::patch::{ArchivePatchResult, ArchivePatcher};

/// Configuration text long enough to be stored compressed.
pub(crate) const CONFIG: &[u8] =
  b"[section]\nvalue = 1\nvalue = 1\nvalue = 1\nvalue = 1\nvalue = 1\nvalue = 1\nvalue = 1\n";

/// [`CONFIG`] with one value changed and the same length, so only a checksum tells them apart.
pub(crate) const CONFIG_EDITED: &[u8] =
  b"[section]\nvalue = 1\nvalue = 1\nvalue = 2\nvalue = 1\nvalue = 1\nvalue = 1\nvalue = 1\n";

/// Longer text than [`CONFIG`], so the pair differs in size and needs no checksum.
pub(crate) const CONFIG_LONGER: &[u8] =
  b"[section]\nvalue = 1\nvalue = 1\nvalue = 1\nvalue = 1\nvalue = 1\nvalue = 1\nvalue = 1\nvalue = 1\n";

/// Bytes that do not compress, standing in for a texture.
pub(crate) const BINARY: &[u8] = &[0x44, 0x44, 0x53, 0x20, 0x01, 0x02, 0x03, 0xfe, 0xff, 0x00];

/// Creates a loose tree in the scratch directory of `scope` and returns its root.
pub(crate) fn create_tree(scope: &str, name: &str, files: &[(&str, &[u8])]) -> PathBuf {
  GeneratedTree::fill(&format!("{scope}/{name}"), files).expect("tree root")
}

/// Packs a scratch tree and returns the archive directory.
pub(crate) fn create_volumes(scope: &str, name: &str, files: &[(&str, &[u8])]) -> PathBuf {
  create_volumes_at(scope, name, None, files)
}

/// Packs a scratch tree under `entry_point`, or the default when `None`, and returns the archive directory.
pub(crate) fn create_volumes_at(
  scope: &str,
  name: &str,
  entry_point: Option<&str>,
  files: &[(&str, &[u8])],
) -> PathBuf {
  let source: PathBuf = create_tree(scope, &format!("{name}-source"), files);
  let destination: PathBuf = GeneratedResources::path(&format!("{scope}/{name}"));
  let mut configured: ArchivePackConfig = ArchivePackConfig::new(&source, &destination, name);

  if let Some(entry_point) = entry_point {
    configured.volume_settings.header =
      Some(ArchivePackHeader::default().with_overrides(&[ArchivePackHeaderEntry::new("entry_point", entry_point)]));
  }

  let _ = xrf_fs::remove_dir_all(&destination);

  let packed: ArchivePackResult = ArchivePacker::pack(&configured).expect("the fixture packs");

  assert!(!packed.volumes.is_empty(), "the fixture published a volume set");

  destination
}

/// Returns the directory a run of `scope` publishes into.
pub(crate) fn destination(scope: &str) -> PathBuf {
  let path: PathBuf = GeneratedResources::path(&format!("{scope}/published"));

  let _ = xrf_fs::remove_dir_all(&path);

  path
}

/// Compares two roots and publishes the difference, with default options.
pub(crate) fn patch(base: &Path, target: &Path, into: &Path) -> ArchivePatchResult {
  ArchivePatcher::patch(&config(base, target, into)).expect("the comparison runs")
}

/// Compares two roots without publishing, with default options.
pub(crate) fn compare(base: &Path, target: &Path, into: &Path) -> ArchivePatchResult {
  ArchivePatcher::compare(&config(base, target, into)).expect("the comparison runs")
}

/// Returns the configuration comparing two separate roots.
pub(crate) fn config(base: &Path, target: &Path, into: &Path) -> ArchivePatchConfig {
  ArchivePatchConfig::new(base, into, "patch").with_target(target)
}

/// Returns the configuration comparing an installation's volumes with its own loose tree.
pub(crate) fn split_config(install: &Path, into: &Path) -> ArchivePatchConfig {
  ArchivePatchConfig::new(install, into, "patch")
}

/// Compares an installation with its own loose tree without publishing.
pub(crate) fn compare_split(install: &Path, into: &Path) -> ArchivePatchResult {
  ArchivePatcher::compare(&split_config(install, into)).expect("the comparison runs")
}

/// Compares an installation with its own loose tree and publishes the difference.
pub(crate) fn patch_split(install: &Path, into: &Path) -> ArchivePatchResult {
  ArchivePatcher::patch(&split_config(install, into)).expect("the comparison runs")
}

/// Returns the engine names of the entries in a published patch, in table order.
pub(crate) fn published_names(destination: &Path) -> Vec<String> {
  let project: ArchiveProject = ArchiveProject::new_shallow(destination).expect("the patch reads back");
  let mut names: Vec<String> = project
    .list_files()
    .filter(|descriptor| !descriptor.is_directory)
    .map(|descriptor| descriptor.name.to_string())
    .collect();

  names.sort();

  names
}

/// Reads the payload of one published entry.
pub(crate) fn published_bytes(destination: &Path, name: &str) -> Vec<u8> {
  let project: ArchiveProject = ArchiveProject::new_shallow(destination).expect("the patch reads back");

  project.read_file_bytes(name).expect("the entry reads back")
}

/// Returns the names of the reported changes.
pub(crate) fn names_of(changes: &[ArchivePatchChange]) -> Vec<&str> {
  changes.iter().map(|change| change.name.as_str()).collect()
}

/// Entries of the base side, which each test edits for its target.
pub(crate) const BASE_FILES: &[(&str, &[u8])] = &[
  ("configs\\system.ltx", CONFIG),
  ("configs\\weapons\\ak74.ltx", CONFIG),
  ("textures\\wall.dds", BINARY),
];

/// Creates an installation: a volume set under `db\`, a loose `gamedata\`, and the `fsgame.ltx` declaring both.
///
/// It declares `$arch_dir$` before `$game_data$`, as the engine's own file does, so the loose tree wins.
pub(crate) fn create_installation(
  scope: &str,
  name: &str,
  archived: &[(&str, &[u8])],
  loose: &[(&str, &[u8])],
) -> PathBuf {
  let root: PathBuf = GeneratedResources::create_dir(&format!("{scope}/{name}")).expect("installation root");

  let packed: PathBuf = create_volumes(scope, &format!("{name}-db"), archived);

  xrf_fs::create_dir_all(root.join("db")).expect("installation db directory");

  for volume in xrf_fs::read_dir(&packed).expect("the packed fixture lists") {
    let volume: xrf_fs::DirEntry = volume.expect("a packed volume");

    xrf_fs::copy(volume.path(), root.join("db").join(volume.file_name())).expect("volume copied into the installation");
  }

  for (entry, contents) in loose {
    let path: PathBuf = root.join("gamedata").join(entry.replace('\\', "/"));

    xrf_fs::create_dir_all(path.parent().expect("entry parent")).expect("loose directory");
    xrf_fs::write(&path, contents).expect("loose file");
  }

  xrf_fs::create_dir_all(root.join("gamedata")).expect("loose root");
  xrf_fs::write(
    root.join("fsgame.ltx"),
    concat!(
      "$app_data_root$ = true|  false| $fs_root$|  _appdata_\\\n",
      "$arch_dir$      = false| false| $fs_root$|  db\\\n",
      "$game_data$     = false| true|  $fs_root$|  gamedata\\\n"
    ),
  )
  .expect("fsgame declared");

  root
}
