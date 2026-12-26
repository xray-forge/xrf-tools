use std::path::{Path, PathBuf};

use xrf_error::{XrfError, XrfResult};
use xrf_fs::{File, StagedFile, format_path};

use crate::change::disk::XrayJournalEntry;

/// File a commit swaps: its target, the new content staged beside it, and the kept copy of the old file.
#[derive(Debug)]
pub(crate) struct XraySwappedFile {
  pub(crate) target: PathBuf,
  /// New content beside the target; `None` for a delete.
  pub(crate) staged: Option<StagedFile>,
  /// Path that keeps the old file until the commit is done; `None` when the target did not exist.
  pub(crate) backup: Option<PathBuf>,
}

impl XraySwappedFile {
  /// Returns the journal entry of this file.
  pub(crate) fn to_entry(&self) -> XrayJournalEntry {
    XrayJournalEntry {
      target: self.target.clone(),
      staged: self
        .staged
        .as_ref()
        .map(|staged| staged.get_staged_path().to_path_buf()),
      backup: self.backup.clone(),
    }
  }

  /// Keeps the old file, then moves the staged content over the target or deletes the target.
  ///
  /// # Errors
  ///
  /// Returns an error when the kept copy cannot be made, a delete names a file not on disk, or the move fails.
  pub(crate) fn swap(&mut self) -> XrfResult<()> {
    if let Some(backup) = &self.backup {
      Self::keep(&self.target, backup)?;
    } else if self.staged.is_none() {
      return Err(XrfError::invalid(format!(
        "cannot delete '{}': it is not on disk",
        format_path(&self.target)
      )));
    }

    match self.staged.take() {
      Some(staged) => staged.publish(),
      None => xrf_fs::remove_file(&self.target),
    }
    .map_err(|error| XrfError::invalid(format!("failed to write '{}': {error}", format_path(&self.target))))
  }

  /// Keeps the file at `target` under the name `backup`, as a hard link or, where the volume refuses one, a synced
  /// copy.
  fn keep(target: &Path, backup: &Path) -> XrfResult<()> {
    if xrf_fs::hard_link(target, backup).is_ok() {
      return Ok(());
    }

    xrf_fs::copy(target, backup)
      .and_then(|_| File::open(backup)?.sync_all())
      .map_err(|error| XrfError::invalid(format!("failed to keep '{}': {error}", format_path(target))))
  }
}
