use std::path::{Path, PathBuf};

use xrf_fs::format_path;

use crate::change::XrayDiskJournal;
use crate::source::directory::WalkedTree;

/// Files below one physical root, by root-relative path.
#[derive(Clone, Debug)]
pub(crate) struct DirectoryAssetIndex {
  root: PathBuf,
  /// Root-relative paths in path order as walked, then files created since in the order they were added.
  assets: Vec<PathBuf>,
  is_partial: bool,
}

impl DirectoryAssetIndex {
  /// Indexes files below `root` recursively in path order, on this thread. Directory links, `.git` and hidden staging
  /// siblings (`.<name>.xrf-…`) are skipped, and unreadable entries are skipped with a warning.
  ///
  /// Interrupted commits found below `root` are settled first, so call it only when no commit of this process can be
  /// running, as under a host's mount lock.
  pub(crate) fn read(root: impl AsRef<Path>) -> Self {
    let root: &Path = root.as_ref();
    let (index, journals): (Self, Vec<PathBuf>) = Self::walk(root, WalkedTree::read);

    if journals.is_empty() {
      return index;
    }

    for journal in &journals {
      XrayDiskJournal::recover(&root.join(journal));
    }

    // Walked again, because settling a commit moves files back or removes them.
    Self::walk(root, WalkedTree::read).0
  }

  /// Indexes files as [`Self::read`] does, but in parallel on the caller's pool and without touching the disk. Returns
  /// `None` when a commit journal is found, because a running commit cannot be told from an interrupted one.
  ///
  /// Call it under no lock: the calling thread may run other jobs of the pool meanwhile.
  pub(crate) fn read_unsettled(root: impl AsRef<Path>) -> Option<Self> {
    let root: &Path = root.as_ref();
    let (index, journals): (Self, Vec<PathBuf>) = Self::walk(root, WalkedTree::read_parallel);

    journals.is_empty().then_some(index)
  }

  /// Creates an index of `assets` as a walk of `root` would, including names a host filesystem cannot hold together,
  /// such as two differing only by case.
  #[cfg(test)]
  pub(crate) fn of(root: impl Into<PathBuf>, assets: &[&str]) -> Self {
    Self {
      root: root.into(),
      assets: assets.iter().map(PathBuf::from).collect(),
      is_partial: false,
    }
  }

  /// Indexes the files `read` finds below `root`, and returns the commit journals found with them.
  fn walk(root: &Path, read: fn(&Path, &Path) -> WalkedTree) -> (Self, Vec<PathBuf>) {
    xrf_profiler::scope!("vfs walk loose tree");
    log::debug!("reading directory assets from {}", format_path(root));

    let WalkedTree {
      files,
      journals,
      is_partial,
    } = read(root, Path::new(""));

    log::debug!("read {} directory assets from {}", files.len(), format_path(root));

    (
      Self {
        root: root.to_path_buf(),
        assets: files,
        is_partial,
      },
      journals,
    )
  }

  /// Returns the root from which relative paths are measured.
  pub(crate) fn root(&self) -> &Path {
    &self.root
  }

  /// Returns whether the walk could not read something that exists, so files may be missing.
  pub(crate) fn is_partial(&self) -> bool {
    self.is_partial
  }

  /// Iterates over the root-relative paths of all files in index order.
  pub(crate) fn assets(&self) -> impl Iterator<Item = &Path> {
    self.assets.iter().map(PathBuf::as_path)
  }

  /// Returns the root-relative path of the file at `index`.
  pub(crate) fn asset(&self, index: usize) -> &Path {
    &self.assets[index]
  }

  /// Returns the index of a file, adding it when it is not indexed yet.
  pub(crate) fn find_or_push(&mut self, relative_path: &Path) -> usize {
    match self.assets.iter().position(|asset| asset == relative_path) {
      Some(index) => index,
      None => self.push(relative_path.to_path_buf()),
    }
  }

  /// Adds a file created since the walk and returns its index.
  pub(crate) fn push(&mut self, relative_path: PathBuf) -> usize {
    self.assets.push(relative_path);

    self.assets.len() - 1
  }
}

#[cfg(test)]
mod tests {
  use std::path::{Path, PathBuf};

  use xrf_testing::{GeneratedResources, GeneratedTree};

  use crate::source::directory::DirectoryAssetIndex;

  // Names that sort around a separator, files beside directories, and a deep branch.
  #[test]
  fn both_reads_answer_the_same_files_in_path_order() {
    let root: PathBuf = GeneratedTree::fill_with(
      "directory_asset_index/same_order",
      &[
        "configs/weapons/ak74/hud.ltx",
        "configs/a.ltx",
        "configs-old/a.ltx",
        "configs.ltx",
        "textures/b.dds",
        "textures/a/a.dds",
        "a.txt",
        ".git/config",
        "textures/.git/lfs/objects/00/a.dds",
      ],
      "payload",
    )
    .expect("the tree is creatable");

    let alone: DirectoryAssetIndex = DirectoryAssetIndex::read(&root);
    let parallel: DirectoryAssetIndex = DirectoryAssetIndex::read_unsettled(&root).expect("no journal stands in it");
    let paths: Vec<&Path> = alone.assets().collect();

    assert_eq!(paths.len(), 7);
    assert!(paths.is_sorted());
    assert_eq!(parallel.assets().collect::<Vec<&Path>>(), paths);
  }

  #[test]
  fn a_directory_that_is_not_there_indexes_nothing() {
    let root: PathBuf = GeneratedResources::create_dir("directory_asset_index/absent").expect("the tree is creatable");

    xrf_fs::remove_dir(&root).expect("the directory is removed");

    assert_eq!(DirectoryAssetIndex::read(&root).assets().count(), 0);
    assert_eq!(
      DirectoryAssetIndex::read_unsettled(&root)
        .expect("no journal stands in it")
        .assets()
        .count(),
      0
    );
  }
}
