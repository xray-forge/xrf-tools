use std::path::{Path, PathBuf};

use xrf_fs::format_path;
use xrf_job::parallel::prelude::*;

use crate::change::XrayDiskJournal;
use crate::source::directory::WalkedDirectory;

/// The files below one physical root, each by its root-relative path.
#[derive(Clone, Debug)]
pub(crate) struct DirectoryAssetIndex {
  root: PathBuf,
  /// Root-relative paths, in relative-path order as walked, then any created since in the order they were added.
  assets: Vec<PathBuf>,
}

impl DirectoryAssetIndex {
  /// Indexes files below `root` recursively in relative-path order, after cleaning up interrupted commits, one directory
  /// at a time on this thread. Directory links and hidden staging siblings (`.<name>.xrf-…`) are skipped; unreadable
  /// entries are warned about and skipped.
  ///
  /// A journal found may be settled only where no commit of this process can be under way, as under a host's mount lock.
  pub(crate) fn read(root: impl AsRef<Path>) -> Self {
    let root: &Path = root.as_ref();
    let read = |level: Vec<PathBuf>| -> Vec<WalkedDirectory> {
      level
        .iter()
        .map(|directory| WalkedDirectory::read(root, directory))
        .collect()
    };
    let (index, journals): (Self, Vec<PathBuf>) = Self::walk(root, read);

    if journals.is_empty() {
      return index;
    }

    for journal in &journals {
      XrayDiskJournal::recover(&root.join(journal));
    }

    // Once more, since settling a commit moves files back or removes them.
    Self::walk(root, read).0
  }

  /// Indexes files below `root` as [`Self::read`] does, its directories read in parallel on the caller's pool and nothing
  /// on disk touched; `None` where a commit's journal stands below it, since a commit under way cannot be told from one
  /// cut short.
  ///
  /// The caller holds no lock: its thread may take any other job of the pool meanwhile.
  pub(crate) fn read_unsettled(root: impl AsRef<Path>) -> Option<Self> {
    let root: &Path = root.as_ref();
    let (index, journals): (Self, Vec<PathBuf>) = Self::walk(root, |level| {
      level
        .par_iter()
        .map(|directory| WalkedDirectory::read(root, directory))
        .collect()
    });

    journals.is_empty().then_some(index)
  }

  /// An index of `assets` as a walk of `root` would have found them, for a test about files a host filesystem cannot
  /// hold side by side, such as two names differing only by case on Windows.
  #[cfg(test)]
  pub(crate) fn of(root: impl Into<PathBuf>, assets: &[&str]) -> Self {
    Self {
      root: root.into(),
      assets: assets.iter().map(PathBuf::from).collect(),
    }
  }

  /// Indexes the files below `root`, answering the commit journals found beside them too: the tree is taken a level at a
  /// time, `read` reading the directories of one.
  fn walk(root: &Path, read: impl Fn(Vec<PathBuf>) -> Vec<WalkedDirectory>) -> (Self, Vec<PathBuf>) {
    xrf_profiler::scope!("vfs walk loose tree");
    log::debug!("reading directory assets from {}", format_path(root));

    let mut assets: Vec<PathBuf> = Vec::new();
    let mut journals: Vec<PathBuf> = Vec::new();
    let mut level: Vec<PathBuf> = vec![PathBuf::new()];

    while !level.is_empty() {
      let mut below: Vec<PathBuf> = Vec::new();

      for walked in read(level) {
        assets.extend(walked.files);
        journals.extend(walked.journals);
        below.extend(walked.directories);
      }

      level = below;
    }

    assets.sort();

    log::debug!("read {} directory assets from {}", assets.len(), format_path(root));

    (
      Self {
        root: root.to_path_buf(),
        assets,
      },
      journals,
    )
  }

  /// Returns the root from which relative paths are measured.
  pub(crate) fn root(&self) -> &Path {
    &self.root
  }

  /// Iterates over all indexed files' root-relative paths in index order.
  pub(crate) fn assets(&self) -> impl Iterator<Item = &Path> {
    self.assets.iter().map(PathBuf::as_path)
  }

  /// The root-relative path of the file at `index`.
  pub(crate) fn asset(&self, index: usize) -> &Path {
    &self.assets[index]
  }

  /// The index of a file below the root, added where the index does not hold it yet.
  pub(crate) fn find_or_push(&mut self, relative_path: &Path) -> usize {
    match self.assets.iter().position(|asset| asset == relative_path) {
      Some(index) => index,
      None => self.push(relative_path.to_path_buf()),
    }
  }

  /// Adds a file created below the root since it was walked, answering its index.
  pub(crate) fn push(&mut self, relative_path: PathBuf) -> usize {
    self.assets.push(relative_path);

    self.assets.len() - 1
  }
}

#[cfg(test)]
mod tests {
  use std::fs;
  use std::path::{Path, PathBuf};

  use xrf_testing::{GeneratedResources, GeneratedTree};

  use crate::source::directory::DirectoryAssetIndex;

  // Names around a separator's order, files beside directories and a deep branch: both walks answer one sorted list.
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

    fs::remove_dir(&root).expect("the directory is removed");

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
