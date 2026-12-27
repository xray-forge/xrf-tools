use std::io::{Read, Result as IoResult};
use std::path::{Path, PathBuf};

use xrf_error::{XrfError, XrfResult};
use xrf_fs::{File, format_path};

use crate::asset::XrayAssetContainer;
use crate::path::{XrayPathCollision, is_component_prefix, resolve_host_relative};
use crate::source::directory::{DirectoryAssetIndex, XrayAssetIndex};
use crate::source::{XrayAssetSource, XrayFileStamp, XraySourceKind, label_from_path};

/// Directory of loose files, indexed when mounted.
///
/// Files that normalize to one logical path are reported by [`XrayAssetSource::get_collisions`], not refused, because
/// one source has no priority order to choose by.
#[derive(Debug)]
pub(crate) struct XrayDirectorySource {
  label: String,
  index: XrayAssetIndex,
}

impl XrayDirectorySource {
  /// Walks and indexes a directory of loose assets.
  ///
  /// # Errors
  ///
  /// Returns an error when a path is not a valid X-Ray logical path.
  pub(crate) fn read(root: impl AsRef<Path>) -> XrfResult<Self> {
    Self::read_ignoring(root, &[])
  }

  /// Walks and indexes a directory, omitting logical prefixes. The list applies to this source alone, so another mount
  /// can still serve the same prefix.
  ///
  /// # Errors
  ///
  /// Returns an error when a prefix or path is not a valid X-Ray logical path.
  pub(crate) fn read_ignoring(root: impl AsRef<Path>, ignored: &[String]) -> XrfResult<Self> {
    Self::of(DirectoryAssetIndex::read(root), ignored)
  }

  /// Reads the directory in parallel on the caller's pool, without settling commits. Returns `None` when a commit
  /// journal is found ([`DirectoryAssetIndex::read_unsettled`]). Call it under no lock.
  ///
  /// # Errors
  ///
  /// Returns an error as [`Self::read_ignoring`] does.
  pub(crate) fn read_unsettled(root: impl AsRef<Path>, ignored: &[String]) -> XrfResult<Option<Self>> {
    DirectoryAssetIndex::read_unsettled(root)
      .map(|directory| Self::of(directory, ignored))
      .transpose()
  }

  fn of(directory: DirectoryAssetIndex, ignored: &[String]) -> XrfResult<Self> {
    Ok(Self {
      label: label_from_path(directory.root()),
      index: XrayAssetIndex::new(directory, ignored)?,
    })
  }

  /// Returns this source, or `None` when files may be missing from it.
  fn into_whole(self) -> Option<Box<dyn XrayAssetSource>> {
    (!self.index.is_partial()).then(|| -> Box<dyn XrayAssetSource> { Box::new(self) })
  }

  /// Returns the file on disk that holds a source-relative path.
  ///
  /// # Errors
  ///
  /// Returns a not-found error when the source holds no such path.
  fn require_file(&self, path: &str) -> XrfResult<PathBuf> {
    match self.index.find(path)? {
      Some(asset) => Ok(asset.absolute_path()),
      None => Err(XrfError::not_found(format!(
        "no asset '{path}' under root {}",
        format_path(self.get_root_path())
      ))),
    }
  }

  fn new_read_error(absolute: &Path, error: &std::io::Error) -> XrfError {
    XrfError::io(
      format!("failed to read '{}': {error}", format_path(absolute)),
      error.kind(),
    )
  }
}

impl XrayAssetSource for XrayDirectorySource {
  fn get_label(&self) -> &str {
    &self.label
  }

  fn get_kind(&self) -> XraySourceKind {
    XraySourceKind::Directory
  }

  fn is_writable(&self) -> bool {
    true
  }

  fn get_root_path(&self) -> &Path {
    self.index.root()
  }

  fn contains(&self, path: &str) -> bool {
    self.index.find(path).ok().flatten().is_some()
  }

  fn locate(&self, path: &str) -> Option<XrayAssetContainer> {
    self
      .index
      .find(path)
      .ok()
      .flatten()
      .map(|asset| XrayAssetContainer::Directory {
        relative_path: asset.relative_path().to_path_buf(),
        root: self.index.root().to_path_buf(),
      })
  }

  fn read(&self, path: &str) -> XrfResult<Vec<u8>> {
    let absolute: PathBuf = self.require_file(path)?;

    xrf_fs::read(&absolute).map_err(|error| Self::new_read_error(&absolute, &error))
  }

  /// Reads at most `count` bytes from the file.
  fn read_head(&self, path: &str, count: usize) -> XrfResult<Vec<u8>> {
    let absolute: PathBuf = self.require_file(path)?;
    let mut bytes: Vec<u8> = Vec::new();

    File::open(&absolute)
      .and_then(|file| file.take(count as u64).read_to_end(&mut bytes))
      .map_err(|error| Self::new_read_error(&absolute, &error))?;

    Ok(bytes)
  }

  /// Returns the indexed file in its on-disk case, or the place of a new one below the root.
  fn get_writable_path(&self, path: &str) -> Option<PathBuf> {
    match self.index.find(path).ok()? {
      Some(asset) => Some(asset.absolute_path()),
      None => Some(self.get_root_path().join(resolve_host_relative(path))),
    }
  }

  fn find_ignored_prefix(&self, path: &str) -> Option<&str> {
    self.index.find_ignored_prefix(path)
  }

  fn with_changes(&self, created: &[&str], deleted: &[&str]) -> XrfResult<Box<dyn XrayAssetSource>> {
    Ok(Box::new(Self {
      index: self.index.with_changes(created, deleted)?,
      label: self.label.clone(),
    }))
  }

  fn read_again(&self) -> XrfResult<Option<Box<dyn XrayAssetSource>>> {
    Self::read_ignoring(self.get_root_path(), self.index.ignored()).map(|source| source.into_whole())
  }

  fn read_again_parallel(&self) -> XrfResult<Option<Box<dyn XrayAssetSource>>> {
    Self::read_unsettled(self.get_root_path(), self.index.ignored()).map(|source| source.and_then(Self::into_whole))
  }

  fn list_entries<'a>(&'a self, prefix: Option<&'a str>) -> Box<dyn Iterator<Item = String> + 'a> {
    let Some(prefix) = prefix else {
      return Box::new(self.index.assets().map(|asset| asset.logical_path().to_string()));
    };

    Box::new(
      self
        .index
        .assets_starting_with(prefix)
        .map(|asset| asset.logical_path().to_string())
        .filter(move |path| is_component_prefix(path, prefix)),
    )
  }

  /// Counts indexed identities, so ignored prefixes and colliding files are left out.
  fn count_entries(&self) -> usize {
    self.index.len()
  }

  fn get_size(&self, path: &str) -> Option<u64> {
    self
      .index
      .find(path)
      .ok()
      .flatten()
      .and_then(|asset| xrf_fs::metadata(asset.absolute_path()).ok())
      .map(|metadata| metadata.len())
  }

  fn get_stamp(&self, path: &str) -> IoResult<Option<XrayFileStamp>> {
    match self.index.find(path) {
      Ok(Some(asset)) => XrayFileStamp::read(&asset.absolute_path()),
      _ => Ok(None),
    }
  }

  fn get_collisions(&self) -> &[XrayPathCollision] {
    self.index.collisions()
  }
}

#[cfg(test)]
mod tests {
  use std::path::PathBuf;

  use xrf_testing::{GeneratedResources, GeneratedTree};

  use crate::source::{XrayAssetSource, XrayDirectorySource, XraySourceKind};

  fn source(name: &str, files: &[&str]) -> XrayDirectorySource {
    let root: PathBuf = GeneratedTree::fill_with(&format!("xray_directory_source/{name}"), files, "payload")
      .expect("test tree is creatable");

    XrayDirectorySource::read(&root).expect("root indexes")
  }

  #[test]
  fn reports_itself_as_a_writable_directory() {
    let source: XrayDirectorySource = source("writable", &["textures/wpn/wpn_ak74.dds"]);

    assert_eq!(source.get_kind(), XraySourceKind::Directory);
    assert!(source.is_writable());
  }

  #[test]
  fn contains_and_reads_by_logical_path() {
    let source: XrayDirectorySource = source("reads", &["textures/wpn/wpn_ak74.dds"]);

    assert!(source.contains("textures\\wpn\\wpn_ak74.dds"));
    assert!(!source.contains("textures\\wpn\\wpn_val.dds"));
    assert_eq!(source.read("textures\\wpn\\wpn_ak74.dds").unwrap(), b"payload");
  }

  #[test]
  fn refuses_to_read_a_path_it_does_not_hold() {
    let source: XrayDirectorySource = source("absent", &["textures/wpn/wpn_ak74.dds"]);

    assert!(source.read("textures\\wpn\\wpn_val.dds").is_err());
  }

  #[test]
  fn writes_an_indexed_file_where_it_is_and_a_new_one_below_the_root() {
    let source: XrayDirectorySource = source("writable_paths", &["Configs/System.ltx"]);

    assert!(
      source
        .get_writable_path("configs\\system.ltx")
        .is_some_and(|path| path.ends_with("Configs/System.ltx")),
      "the file keeps the case it has on disk"
    );
    assert_eq!(
      source.get_writable_path("configs\\game.ltx"),
      Some(source.get_root_path().join("configs").join("game.ltx"))
    );
  }

  #[test]
  fn takes_created_and_deleted_files_without_walking_again() {
    let source: XrayDirectorySource = source("changes", &["configs/system.ltx", "configs/game.ltx"]);

    xrf_fs::write(source.get_root_path().join("configs/weather.ltx"), b"weather").expect("a file is created");

    let changed = source
      .with_changes(&["configs\\weather.ltx"], &["configs\\game.ltx"])
      .expect("the source takes the changes");
    let entries: Vec<String> = changed.list_entries(None).collect();

    assert_eq!(entries, ["configs\\system.ltx", "configs\\weather.ltx"]);
    assert_eq!(changed.read("configs\\weather.ltx").unwrap(), b"weather");
    assert_eq!(source.count_entries(), 2, "the source changed from stays as it was");
  }

  #[test]
  fn leaves_a_created_file_under_an_ignored_prefix_out() {
    let root: PathBuf =
      GeneratedResources::create_dir("xray_directory_source/ignored_changes").expect("the tree is creatable");

    xrf_fs::create_dir_all(root.join("configs")).expect("the tree is creatable");

    let source: XrayDirectorySource =
      XrayDirectorySource::read_ignoring(&root, &[String::from("configs\\wip")]).expect("the root indexes");
    let changed = source
      .with_changes(&["configs\\wip\\draft.ltx"], &[])
      .expect("the source takes the change");

    assert_eq!(changed.count_entries(), 0);
  }

  #[test]
  fn enumerates_every_entry_and_narrows_by_prefix() {
    let source: XrayDirectorySource = source(
      "enumerates",
      &[
        "textures/wpn/wpn_ak74.dds",
        "configs/system.ltx",
        "configs/weapons/ak74.ltx",
      ],
    );

    let all: Vec<String> = source.list_entries(None).collect();
    let configs: Vec<String> = source.list_entries(Some("configs")).collect();

    assert_eq!(all.len(), 3);
    assert_eq!(configs.len(), 2);
    assert!(configs.iter().all(|path| path.starts_with("configs\\")));
  }

  #[test]
  fn a_prefix_matches_on_component_boundaries_only() {
    // `configs_backup` must not match the prefix `configs`. `configs-old` and `configs.ltx` sort between `configs` and
    // `configs\`, inside the range a listing walks.
    let source: XrayDirectorySource = source(
      "boundaries",
      &[
        "configs/system.ltx",
        "configs_backup/system.ltx",
        "configs-old/system.ltx",
        "configs.ltx",
      ],
    );

    let configs: Vec<String> = source.list_entries(Some("configs")).collect();

    assert_eq!(configs, vec![String::from("configs\\system.ltx")]);
  }
}
