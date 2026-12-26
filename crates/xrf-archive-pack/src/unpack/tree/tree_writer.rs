use std::ffi::OsStr;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::Duration;

use xrf_collections::{HashMap, HashSet};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{File, HostDestination, HostRelativePath, StagedTree, WrittenFiles};
use xrf_job::parallel::prelude::*;
use xrf_job::{JobHandle, JobOutcome, JobScope};

use crate::unpack::{ArchiveExtractOptions, TreeEntry, TreeWriteSummary};

/// Writes entries below a destination root on the installed pool.
pub(crate) struct TreeWriter;

impl TreeWriter {
  /// Creates the directories of the entries, writes each payload through `write` into a [`StagedTree`], and puts all
  /// files in place together.
  ///
  /// A cancelled run puts in place the files it had finished, each of them whole.
  ///
  /// # Errors
  ///
  /// Returns an already-exists error naming existing files that an unforced run would replace, and any error of
  /// creating a directory, `write`, staging or publishing. Only a failed publish can leave some files changed.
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

    let tree: StagedTree = StagedTree::open(destination)?;
    let prepared: HashMap<PathBuf, PathBuf> = {
      let preparing: JobScope = job.enter(ArchiveExtractOptions::PHASE_PREPARE, None);

      Self::create_directories(&tree, entries, &preparing)?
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
          // Checked only between entries, because a cancelled run keeps its files and each must be whole.
          job.check_cancelled()?;

          // Directories already exist, and an entry whose host file a later entry also writes is skipped. Both still
          // count as progress, so it reaches the number of entries.
          if !entry.is_directory && written_by.get(&Self::format_host_key(&entry.relative)) == Some(&index) {
            let mut written: u64 = 0;

            Self::write_file(&tree, &prepared, &entry.relative, |target| {
              written = write(&entry.source, target)?;

              Ok(())
            })?;

            files.fetch_add(1, Ordering::Relaxed);
            bytes.fetch_add(written, Ordering::Relaxed);
          }

          writing.advance();

          Ok(())
        });

      // The run's own cancellation is not a failure.
      match outcome {
        Ok(()) => false,
        Err(XrfError::Cancelled { .. }) => true,
        Err(error) => return Err(error),
      }
    };

    {
      let _publishing: JobScope = job.enter(ArchiveExtractOptions::PHASE_PUBLISH, None);

      tree.publish()?;
    }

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

  /// Returns the index of the last entry for each host file, so two workers never write one file at once.
  fn find_writers<T>(entries: &[TreeEntry<T>]) -> HashMap<String, usize> {
    entries
      .iter()
      .enumerate()
      .filter(|(_, entry)| !entry.is_directory)
      .map(|(index, entry)| (Self::format_host_key(&entry.relative), index))
      .collect()
  }

  /// Returns a key equal for names of one host file: Windows and macOS ignore case.
  fn format_host_key(relative: &HostRelativePath) -> String {
    let path: String = relative.as_path().to_string_lossy().into_owned();

    if cfg!(any(windows, target_os = "macos")) {
      path.to_lowercase()
    } else {
      path
    }
  }

  /// Writes the file of one entry, using the parent directory that was already created and checked.
  fn write_file(
    tree: &StagedTree,
    prepared: &HashMap<PathBuf, PathBuf>,
    relative: &HostRelativePath,
    write: impl FnOnce(&mut File) -> XrfResult,
  ) -> XrfResult {
    let verified: Option<(&PathBuf, &OsStr)> = relative
      .as_path()
      .parent()
      .and_then(|parent| prepared.get(parent))
      .zip(relative.file_name());

    match verified {
      Some((parent, name)) => tree.write_file_in(parent, name, write),
      None => tree.write_file(relative, write),
    }
  }

  /// Creates every directory the entries need and returns the host path of each.
  fn create_directories<T>(
    tree: &StagedTree,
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
      let host: PathBuf = tree.create_directory(&path)?;

      created.insert(path.as_path().to_path_buf(), host);
      preparing.advance();
    }

    Ok(created)
  }
}
