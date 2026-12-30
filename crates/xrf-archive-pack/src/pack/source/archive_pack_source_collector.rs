//! Walk of the source tree that selects what a packing run writes.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use xrf_error::{XrfError, XrfResult};
use xrf_fs::walkdir::{DirEntry, Error as WalkError, WalkDir};
use xrf_fs::{StagedFile, format_path};
use xrf_job::JobScope;

use crate::pack::config::{ArchivePackConfig, ArchivePackDirectory};
use crate::pack::source::{
  ArchivePackEntry, ArchivePackExcludedDirectory, ArchivePackNameTable, ArchivePackOmissions, ArchivePackSource,
};
use crate::path::{normalize_archive_name, resolve_archive_name};

/// Files, directories and omissions found so far by one walk.
pub(crate) struct ArchivePackSourceCollector {
  files: Vec<ArchivePackEntry>,
  directories: Vec<String>,
  omitted: ArchivePackOmissions,
}

impl ArchivePackSourceCollector {
  /// Walks the configured roots and selects the files and directories to pack.
  ///
  /// Files come out sorted by engine name, one per name, so the output is reproducible. The progress in `collecting`
  /// has no total, because only the walk can find it. Omitted files are always counted, but their names are kept only
  /// with `is_recording_omissions`.
  ///
  /// # Errors
  ///
  /// Returns an error for a root or subtree that cannot be read, a listed file that does not exist, and a name
  /// [`ArchivePackNameTable::register`] refuses.
  pub(crate) fn collect_opt(
    config: &ArchivePackConfig,
    collecting: &JobScope,
    is_recording_omissions: bool,
  ) -> XrfResult<ArchivePackSource> {
    let mut collector: Self = Self {
      files: Vec::new(),
      directories: Vec::new(),
      omitted: ArchivePackOmissions::new(is_recording_omissions),
    };

    collector.walk(config)?;
    collector.register(config, collecting)
  }

  /// Walks every root the configuration selects.
  fn walk(&mut self, config: &ArchivePackConfig) -> XrfResult<()> {
    // A configuration that names nothing packs the whole tree, as xrCompress does for a directory without an LTX.
    if config.include_directories.is_empty() && config.include_files.is_empty() {
      self.collect_directory(
        config,
        &ArchivePackDirectory {
          path: String::new(),
          is_recursive: true,
        },
      )?;
    }

    for directory in &config.include_directories {
      self.collect_directory(config, directory)?;
    }

    for name in &config.include_files {
      self.collect_file(config, name)?;
    }

    Ok(())
  }

  /// Registers the found names and reports the number of selected files as progress.
  fn register(self, config: &ArchivePackConfig, collecting: &JobScope) -> XrfResult<ArchivePackSource> {
    let names: ArchivePackNameTable = ArchivePackNameTable::register(config, self.files, self.directories)?;

    // Counted only now, because registration folds duplicates and a running count would go down again.
    collecting.advance_by(names.get_files().len() as u64);

    Ok(ArchivePackSource {
      names,
      omitted: self.omitted.finish(),
    })
  }

  /// Adds one file of `[include_files]`, which bypasses the selection rules as in xrCompress. A file that does not
  /// exist is an error.
  fn collect_file(&mut self, config: &ArchivePackConfig, name: &str) -> XrfResult<()> {
    let name: String = normalize_archive_name(name);
    let path: PathBuf = config.source.join(name.replace('\\', "/"));

    path.metadata()?;

    self.files.push(ArchivePackEntry::of_host(name, path));

    Ok(())
  }

  fn collect_directory(&mut self, config: &ArchivePackConfig, directory: &ArchivePackDirectory) -> XrfResult<()> {
    // Normalized first, because a rule with a leading separator would otherwise join as an absolute path.
    let prefix: String = normalize_archive_name(&directory.path);
    let root: PathBuf = if prefix.is_empty() {
      config.source.clone()
    } else {
      config.source.join(prefix.replace('\\', "/"))
    };

    if !Self::is_present_source_root(&root)? {
      return Ok(());
    }

    // A non-recursive include still lists its immediate subdirectories, like `FS_ListFolders` without `FS_RootOnly`.
    let walk: WalkDir = if directory.is_recursive {
      WalkDir::new(&root)
    } else {
      WalkDir::new(&root).max_depth(1)
    };

    // Any walk failure ends the run, because an archive missing an unreadable subtree would look complete.
    //
    // Excluded directories are recorded in the filter, since a pruned directory is never yielded. The filter borrows
    // the walk, so it fills a separate collector that is merged afterwards.
    let mut pruned: ArchivePackOmissions = self.omitted.new_sibling();

    for entry in walk.into_iter().filter_entry(|entry| {
      let Some(name) = Self::pruned_directory_name(config, entry) else {
        return true;
      };

      pruned.record_directory(ArchivePackExcludedDirectory {
        name,
        is_recursive: true,
      });

      false
    }) {
      let entry: DirEntry = entry.map_err(|error| Self::walk_error(&root, error))?;
      let path: &Path = entry.path();
      let name: String = resolve_archive_name(&config.source, path)?;

      if name.is_empty() {
        continue;
      }

      if config.is_excluded_directory(&name) {
        // Recursive exclusions were pruned above, so this is a plain one. It can also match a file by name, which is
        // not recorded as a directory.
        if entry.file_type().is_dir() {
          self.omitted.record_directory(ArchivePackExcludedDirectory {
            name,
            is_recursive: false,
          });
        }

        continue;
      }

      if entry.file_type().is_dir() {
        self.directories.push(name);
      } else if entry.file_type().is_file() {
        if let Some(reason) = config.get_skip_reason(&name) {
          self.omitted.record_file(name, reason);

          continue;
        }

        self.files.push(ArchivePackEntry::of_host(name, path));
      }
    }

    self.omitted.absorb(pruned);

    Ok(())
  }

  /// Returns whether an included root exists.
  ///
  /// A missing root is allowed, so a shared configuration can name optional trees. Any other failure is an error, while
  /// `Path::exists` would report an unreadable directory as missing.
  fn is_present_source_root(root: &Path) -> XrfResult<bool> {
    match xrf_fs::metadata(root) {
      Ok(_) => Ok(true),
      Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
      Err(error) => Err(XrfError::io(
        format!(
          "Failed to read packing source directory '{}': {error}",
          format_path(root)
        ),
        error.kind(),
      )),
    }
  }

  /// Returns an error naming the path the walk could not read, or the root when the walk names none.
  fn walk_error(root: &Path, error: WalkError) -> XrfError {
    let path: String = format_path(error.path().unwrap_or(root)).to_string();

    // The walk error repeats the path, so only its cause is shown.
    match error.io_error() {
      Some(cause) => XrfError::io(format!("Failed to read packing source '{path}': {cause}"), cause.kind()),
      None => XrfError::invalid(format!("Failed to read packing source '{path}': {error}")),
    }
  }

  /// Returns the name of a directory to skip with everything below it, or `None` for one to walk.
  ///
  /// Recursively excluded directories and the staged leftovers of a killed run are skipped, so they need not be
  /// readable. A plainly excluded directory is still walked, because its contents are packed. A directory whose name
  /// cannot be stored is kept, so the walk reports it.
  fn pruned_directory_name(config: &ArchivePackConfig, entry: &DirEntry) -> Option<String> {
    if !entry.file_type().is_dir() {
      return None;
    }

    resolve_archive_name(&config.source, entry.path()).ok().filter(|name| {
      !name.is_empty() && (config.is_recursively_excluded_directory(name) || StagedFile::is_sibling(entry.file_name()))
    })
  }
}
