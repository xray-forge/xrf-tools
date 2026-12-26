use std::io::{ErrorKind, Result as IoResult, Write};
use std::path::{Path, PathBuf};

use xrf_collections::BTreeMap;
use xrf_error::XrfResult;
use xrf_fs::{File, StagedFile, format_path};
use xrf_vfs::XrayInputRecord;

use crate::assets::{AssetMountState, FileStamp};
use crate::tauri_result::TauriResult;

/// Files written by one run, staged beside their targets and published together. The application writes into a game
/// tree only through this.
///
/// Files in a writable loose mount are written as one all-or-nothing commit; others are moved into place one by one.
/// Dropping it unpublished removes everything staged.
#[derive(Debug, Default)]
pub struct AssetWrites {
  staged: Vec<StagedFile>,
  /// Stamps the files must still carry when published, in path order so a refusal always names the same file first.
  unchanged: BTreeMap<PathBuf, Option<FileStamp>>,
}

impl AssetWrites {
  /// Refuses the publish unless the file at `path` still carries `expected`, or is still absent when that is `None`.
  ///
  /// The check runs inside the commit when any staged file is in a writable loose mount, and just before the moves
  /// otherwise.
  pub fn expect_unchanged(&mut self, path: &Path, expected: Option<FileStamp>) {
    self.unchanged.insert(path.to_path_buf(), expected);
  }

  /// Stages in-memory `bytes` for `path`.
  ///
  /// # Errors
  ///
  /// As [`Self::stage_with`].
  pub fn stage_bytes(&mut self, path: &Path, bytes: &[u8]) -> TauriResult {
    self.stage_with(path, |file| file.write_all(bytes))
  }

  /// Stages a file for `path` by streaming it through `write`, for content too large to hold in memory. Missing
  /// directories are created.
  ///
  /// # Errors
  ///
  /// Returns an error naming `path` when a directory cannot be created, `write` fails, or the file cannot be synced.
  pub fn stage_with(&mut self, path: &Path, write: impl FnOnce(&mut File) -> IoResult<()>) -> TauriResult {
    let staged: IoResult<StagedFile> = (|| {
      if let Some(parent) = path.parent() {
        xrf_fs::create_dir_all(parent)?;
      }

      StagedFile::stage_with(path, &StagedFile::name_sibling(path, "staged")?, write)
    })();

    self
      .staged
      .push(staged.map_err(|error| format!("Cannot stage '{}': {error}", format_path(path)))?);

    Ok(())
  }

  /// Stages the file or directory `write` produces for `destination`, for writers that write by path.
  ///
  /// `write` receives a hidden sibling path of `destination`, which is always removed afterwards.
  ///
  /// # Errors
  ///
  /// Returns the error of `write`, or an error naming `destination` when the output cannot be staged.
  pub fn stage_written(&mut self, destination: &Path, write: impl FnOnce(&Path) -> XrfResult) -> TauriResult {
    let staging: PathBuf = StagedFile::name_sibling(destination, "staged")
      .map_err(|error| format!("Cannot stage '{}': {error}", format_path(destination)))?;
    let adopted: TauriResult<Vec<StagedFile>> = write(&staging).map_err(|error| error.to_string()).and_then(|()| {
      Self::adopt(&staging, destination)
        .map_err(|error| format!("Cannot stage '{}': {error}", format_path(destination)))
    });

    // Removes what was not adopted: the writer's directories, or everything after a failure.
    let removed: IoResult<()> = if staging.is_dir() {
      xrf_fs::remove_dir_all(&staging)
    } else {
      xrf_fs::remove_file(&staging)
    };

    if let Err(error) = removed
      && error.kind() != ErrorKind::NotFound
    {
      log::warn!("Could not remove '{}': {error}", format_path(&staging));
    }

    self.staged.extend(adopted?);

    Ok(())
  }

  /// Publishes everything staged and returns every written file, mounted ones first. The publish is refused when
  /// `expected` inputs changed since they were read.
  ///
  /// # Errors
  ///
  /// Returns an error, writing no mounted file, when the commit is refused or fails; a file outside the mounts that
  /// cannot be moved is reported and stops the remaining ones.
  pub fn publish(self, assets: &AssetMountState, expected: Option<&XrayInputRecord>) -> TauriResult<Vec<PathBuf>> {
    assets.write_files(self.staged, expected, &self.unchanged)
  }

  /// Stages every file left in `staging` beside its place under `destination`, in path order. `staging` may also be a
  /// single file, or absent.
  fn adopt(staging: &Path, destination: &Path) -> IoResult<Vec<StagedFile>> {
    if !staging.exists() {
      return Ok(Vec::new());
    }

    if staging.is_file() {
      return Ok(vec![StagedFile::adopt(destination, staging)?]);
    }

    let mut written: Vec<PathBuf> = Vec::new();
    let mut directories: Vec<PathBuf> = vec![staging.to_path_buf()];

    while let Some(directory) = directories.pop() {
      for entry in xrf_fs::read_dir(&directory)? {
        let path: PathBuf = entry?.path();

        if path.is_dir() {
          directories.push(path);
        } else {
          written.push(path);
        }
      }
    }

    written.sort();

    written
      .into_iter()
      .map(|path| {
        let target: PathBuf = destination.join(path.strip_prefix(staging).expect("a written file sits below staging"));

        if let Some(parent) = target.parent() {
          xrf_fs::create_dir_all(parent)?;
        }

        StagedFile::adopt(&target, &path)
      })
      .collect()
  }
}
