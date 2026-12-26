use std::path::{Path, PathBuf};

use xrf_error::{XrfError, XrfResult};
use xrf_fs::{StagedFile, format_path};

use crate::change::disk::XrayJournalEntry;

/// Journal of a commit, written beside its first target and naming every file it swaps.
///
/// After a crash the next mount of the directory settles it: rolled back while files were being swapped, rolled forward
/// once all were.
pub(crate) struct XrayDiskJournal {
  path: PathBuf,
}

impl XrayDiskJournal {
  /// First line while files are being swapped; recovery rolls the commit back.
  const PENDING: &str = "xrf-commit pending";
  /// First line once every file is swapped; recovery rolls forward by removing the kept files.
  const DONE: &str = "xrf-commit done";

  /// Creates the journal of a commit whose first target is `target`, without writing it.
  ///
  /// # Errors
  ///
  /// Returns an error when `target` has no file name or parent directory.
  pub(crate) fn beside(target: &Path) -> XrfResult<Self> {
    Ok(Self {
      path: StagedFile::name_sibling(target, "commit")?,
    })
  }

  /// Writes and syncs the journal naming `entries`, marked done or pending.
  ///
  /// # Errors
  ///
  /// Returns an error when a path is not Unicode, or the journal cannot be staged or published.
  pub(crate) fn write(&self, entries: &[XrayJournalEntry], is_done: bool) -> XrfResult<()> {
    let mut text: String = format!("{}\n", if is_done { Self::DONE } else { Self::PENDING });

    for entry in entries {
      text.push_str(&entry.to_line()?);
      text.push('\n');
    }

    StagedFile::stage(
      &self.path,
      &StagedFile::name_sibling(&self.path, "tmp")?,
      text.as_bytes(),
    )
    .and_then(StagedFile::publish)
    .map_err(|error| XrfError::invalid(format!("failed to journal a commit: {error}")))
  }

  /// Removes the journal of a settled commit; a failure is only logged.
  pub(crate) fn remove(&self) {
    if let Err(error) = xrf_fs::remove_file(&self.path) {
      log::warn!(
        "Could not remove the commit journal {}: {error}",
        format_path(&self.path)
      );
    }

    StagedFile::sync_parent_directory(&self.path);
  }

  /// Returns whether a file name is that of a commit journal.
  pub(crate) fn is_journal(name: &str) -> bool {
    name.starts_with('.') && name.contains(".xrf-commit-")
  }

  /// Settles the commit named by the journal at `path` and removes the journal: a pending commit is rolled back, a done
  /// one rolled forward. An unreadable or unrecognized journal is left in place with a warning.
  pub(crate) fn recover(path: &Path) {
    let journal: Self = Self {
      path: path.to_path_buf(),
    };
    let text: String = match xrf_fs::read_to_string(path) {
      Ok(text) => text,
      Err(error) => {
        log::warn!("Could not read the commit journal {}: {error}", format_path(path));

        return;
      }
    };
    let mut lines = text.lines();
    let state: Option<&str> = lines.next();
    let entries: Vec<XrayJournalEntry> = lines.filter_map(XrayJournalEntry::from_line).collect();

    match state {
      Some(Self::PENDING) => {
        log::warn!(
          "Rolling back a commit of {} file(s) cut short, journalled in {}",
          entries.len(),
          format_path(path)
        );

        XrayJournalEntry::roll_back(&entries);
      }
      Some(Self::DONE) => XrayJournalEntry::roll_forward(&entries),
      _ => {
        log::warn!("Leaving the unrecognised commit journal {}", format_path(path));

        return;
      }
    }

    journal.remove();
  }

  /// Writes the journal an interrupted commit would leave at `path`.
  #[cfg(test)]
  pub(crate) fn write_for_test(path: &Path, is_done: bool, files: &[(&Path, Option<&Path>, Option<&Path>)]) {
    let entries: Vec<XrayJournalEntry> = files
      .iter()
      .map(|(target, staged, backup)| XrayJournalEntry {
        target: target.to_path_buf(),
        staged: staged.map(Path::to_path_buf),
        backup: backup.map(Path::to_path_buf),
      })
      .collect();

    Self {
      path: path.to_path_buf(),
    }
    .write(&entries, is_done)
    .expect("journal written");
  }
}
