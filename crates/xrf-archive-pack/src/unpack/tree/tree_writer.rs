use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::Duration;

use xrf_collections::{HashMap, HashSet};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{File, HostDestination, HostRelativePath, WrittenFiles};
use xrf_job::parallel::prelude::*;
use xrf_job::{JobHandle, JobOutcome, JobScope};

use crate::unpack::{ArchiveExtractOptions, TreeEntry, TreeWriteSummary};

/// Writes a selected set of entries below a destination root, as wide as the installed pool.
pub(crate) struct TreeWriter;

impl TreeWriter {
  /// Refuses, unless `options` force it, a destination already holding a file an entry writes; then creates every
  /// directory the entries need, then writes each file's payload through `write`.
  ///
  /// # Errors
  ///
  /// Returns an already-exists error naming the files found unforced, and whatever creating a directory or file, or
  /// `write`, answers with. A file whose `write` failed is removed first ([`Self::write_file`]).
  pub(crate) fn write<T, F>(
    destination: &HostDestination,
    entries: &[TreeEntry<T>],
    options: &ArchiveExtractOptions,
    write: F,
  ) -> XrfResult<TreeWriteSummary>
  where
    T: Sync,
    F: Fn(&T, &mut File) -> XrfResult<u64> + Sync,
  {
    let job: &JobHandle = &options.job;
    let files: Vec<String> = entries
      .iter()
      .filter(|entry| !entry.is_directory)
      .map(|entry| entry.relative.as_path().to_string_lossy().into_owned())
      .collect();

    WrittenFiles::new(destination.get_root())
      .with_files(files.iter().map(String::as_str))
      .ensure_free(options.is_forced)?;

    let prepared: HashMap<PathBuf, PathBuf> = {
      let preparing: JobScope = job.enter(ArchiveExtractOptions::PHASE_PREPARE, None);

      Self::create_directories(destination, entries, &preparing)?
    };

    let prepared_at: Duration = job.elapsed();
    let written_by: HashMap<String, usize> = Self::find_writers(entries);
    let files: AtomicUsize = AtomicUsize::new(0);
    let bytes: AtomicU64 = AtomicU64::new(0);

    let is_cancelled: bool = {
      let writing: JobScope = job.enter(ArchiveExtractOptions::PHASE_WRITE, Some(entries.len() as u64));

      let outcome: XrfResult = entries
        .par_iter()
        .enumerate()
        .try_for_each(|(index, entry)| -> XrfResult {
          // Before the write rather than after it: a payload already being written cannot be halved without leaving a
          // truncated file that is indistinguishable from a short one, so the only safe boundary is this one.
          job.check_cancelled()?;

          // A directory record carries no payload, and the tree it names was created during preparation; an entry the
          // host stores in the same file as a later one is passed over. Both are counted anyway, so the progress total
          // stays the entry count the caller selected.
          if !entry.is_directory && written_by.get(&Self::format_host_key(&entry.relative)) == Some(&index) {
            let (path, file): (PathBuf, File) = Self::create_file(destination, &prepared, &entry.relative)?;
            let written: u64 = Self::write_file(&path, file, |target| write(&entry.source, target))?;

            files.fetch_add(1, Ordering::Relaxed);
            bytes.fetch_add(written, Ordering::Relaxed);
          }

          writing.advance();

          Ok(())
        });

      // The run's own cancellation is control flow, not a failure, and counts only where it stopped the run. Any other
      // error is the caller's to see.
      match outcome {
        Ok(()) => false,
        Err(XrfError::Cancelled { .. }) => true,
        Err(error) => return Err(error),
      }
    };

    Ok(TreeWriteSummary {
      files: files.into_inner(),
      bytes: bytes.into_inner(),
      outcome: if is_cancelled {
        JobOutcome::Cancelled
      } else {
        JobOutcome::Completed
      },
      prepared_at,
    })
  }

  /// Which entry writes each file the host keeps: the last of the entries it stores in one file, so two workers never
  /// write the same file at once.
  fn find_writers<T>(entries: &[TreeEntry<T>]) -> HashMap<String, usize> {
    entries
      .iter()
      .enumerate()
      .filter(|(_, entry)| !entry.is_directory)
      .map(|(index, entry)| (Self::format_host_key(&entry.relative), index))
      .collect()
  }

  /// The file `relative` lands in as the host tells files apart: Windows names a file regardless of case.
  fn format_host_key(relative: &HostRelativePath) -> String {
    let path: String = relative.as_path().to_string_lossy().into_owned();

    if cfg!(windows) { path.to_lowercase() } else { path }
  }

  /// Writes the file just opened at `path` through `write`, and removes it when `write` fails: a payload that failed its
  /// checksum or its copy leaves a file of the right length, or none of it, either taken for a whole one later.
  ///
  /// # Errors
  ///
  /// Returns what `write` answers with, or an IO error naming both that and the file when it cannot be removed.
  pub(crate) fn write_file<T>(path: &Path, file: File, write: impl FnOnce(&mut File) -> XrfResult<T>) -> XrfResult<T> {
    let mut file: File = file;
    let written: XrfResult<T> = write(&mut file);

    // Closed before it is removed, which Windows refuses for an open file.
    drop(file);

    written.map_err(|error| match xrf_fs::remove_file(path) {
      Ok(()) => error,
      Err(removal) => XrfError::io(
        format!(
          "{error}; the partly written '{}' could not be removed: {removal}",
          path.display()
        ),
        removal.kind(),
      ),
    })
  }

  /// Opens one entry's file, reusing the parent directory the preparation phase already verified, and returns its host
  /// path beside it.
  fn create_file(
    destination: &HostDestination,
    prepared: &HashMap<PathBuf, PathBuf>,
    relative: &HostRelativePath,
  ) -> XrfResult<(PathBuf, File)> {
    let verified: Option<(&PathBuf, &OsStr)> = relative
      .as_path()
      .parent()
      .and_then(|parent| prepared.get(parent))
      .zip(relative.file_name());

    match verified {
      Some((parent, name)) => Ok((parent.join(name), destination.create_file_in(parent, name)?)),
      None => {
        let file: File = destination.create_file(relative)?;

        Ok((destination.resolve_file(relative)?, file))
      }
    }
  }

  /// Creates every directory the entries need, and returns where each one landed.
  fn create_directories<T>(
    destination: &HostDestination,
    entries: &[TreeEntry<T>],
    preparing: &JobScope,
  ) -> XrfResult<HashMap<PathBuf, PathBuf>> {
    let mut set: HashSet<HostRelativePath> = HashSet::new();

    for entry in entries {
      let directory: Option<HostRelativePath> = if entry.is_directory {
        Some(entry.relative.clone())
      } else {
        entry.relative.parent()
      };

      if let Some(directory) = directory {
        set.insert(directory);
      }
    }

    let mut created: HashMap<PathBuf, PathBuf> = HashMap::with_capacity(set.len());

    for path in set {
      let host: PathBuf = destination.create_directory(&path)?;

      created.insert(path.as_path().to_path_buf(), host);
      preparing.advance();
    }

    Ok(created)
  }
}
