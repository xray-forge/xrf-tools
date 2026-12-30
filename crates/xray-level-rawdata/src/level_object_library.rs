use std::io::{Error as IoError, ErrorKind};
use std::path::{Path, PathBuf};

use xray_editable_object::EditableObjectFile;
use xray_object_rawdata::ProvenanceSidecar;
use xrf_collections::BTreeMap;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::walkdir::{DirEntry, WalkDir};
use xrf_fs::{File, format_path};
use xrf_job::JobHandle;

use crate::level_object_library_entry::LevelObjectLibraryEntry;
use crate::provenance::level_scene_finding::LevelSceneFinding;

/// `.object` files under a decompile's library roots, listed once for every step, and those that could not be used.
///
/// Each root is walked in name order, following links and junctions. A link to a directory above it, or to nothing, is
/// recorded instead of followed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LevelObjectLibrary {
  roots: Vec<PathBuf>,
  entries: Vec<LevelObjectLibraryEntry>,
  /// First failure of each file that was not used.
  unread: BTreeMap<PathBuf, String>,
}

impl LevelObjectLibrary {
  const OBJECT_EXTENSION: &'static str = "object";

  /// Lists the objects under `roots`, in their order and each in name order.
  ///
  /// # Errors
  ///
  /// Returns an error when a root is not a directory, or a directory under one cannot be listed.
  pub fn list(roots: &[PathBuf]) -> XrfResult<Self> {
    let mut library: Self = Self {
      roots: roots.to_vec(),
      ..Self::default()
    };

    for root in roots {
      if !root.is_dir() {
        return Err(XrfError::not_found(format!(
          "Object library {} is not a directory",
          format_path(root)
        )));
      }

      library.list_root(root)?;
    }

    Ok(library)
  }

  /// Returns the listed objects, in order.
  #[cfg(test)]
  pub(crate) fn get_entries(&self) -> &[LevelObjectLibraryEntry] {
    &self.entries
  }

  /// Reads each object `is_wanted` accepts, in order, and passes it to `visit`; one that does not read is recorded and
  /// skipped.
  ///
  /// # Errors
  ///
  /// Returns the first error of `visit`, or a cancelled error once `job` is cancelled.
  pub fn read_each(
    &mut self,
    job: &JobHandle,
    is_wanted: impl Fn(&LevelObjectLibraryEntry) -> bool,
    mut visit: impl FnMut(&LevelObjectLibraryEntry, EditableObjectFile) -> XrfResult,
  ) -> XrfResult {
    let Self { entries, unread, .. } = self;

    for entry in entries.iter().filter(|entry| is_wanted(entry)) {
      job.check_cancelled()?;

      // Opened here, so that an open failure does not name the host path.
      match File::open(&entry.path)
        .map_err(XrfError::from)
        .and_then(EditableObjectFile::read_from_file)
      {
        Ok(object) => visit(entry, object)?,
        Err(error) => Self::record(unread, &entry.path, error.to_string()),
      }
    }

    Ok(())
  }

  /// Records the reason the file at `path` was not used, unless one is recorded already.
  pub(crate) fn record_unread(&mut self, path: &Path, cause: String) {
    Self::record(&mut self.unread, path, cause);
  }

  /// Returns a finding per file not used, by root and then in name order.
  ///
  /// A file is named by its path under its root, so findings do not depend on the library's location.
  pub fn list_findings(&self) -> Vec<LevelSceneFinding> {
    let mut findings: Vec<LevelSceneFinding> = Vec::new();

    for (index, root) in self.roots.iter().enumerate() {
      for (path, cause) in &self.unread {
        let Ok(relative) = path.strip_prefix(root) else {
          continue;
        };

        // A root inside an earlier one lists the same files again.
        if self.roots[..index].iter().any(|earlier| path.starts_with(earlier)) {
          continue;
        }

        findings.push(LevelSceneFinding {
          file: LevelObjectLibraryEntry::format_relative(relative),
          object: ProvenanceSidecar::format_source_name(path),
          reason: format!("The object library's file was not used, so nothing in the scene matches it: {cause}"),
        });
      }
    }

    findings
  }

  fn record(unread: &mut BTreeMap<PathBuf, String>, path: &Path, cause: String) {
    unread.entry(path.to_path_buf()).or_insert(cause);
  }

  fn list_root(&mut self, root: &Path) -> XrfResult {
    for walked in WalkDir::new(root).follow_links(true).sort_by_file_name() {
      let entry: DirEntry = match walked {
        Ok(entry) => entry,
        Err(error) => {
          // A broken link only costs its own file, while a directory that cannot be listed leaves the library unknown.
          let cause: Option<&str> = match (error.loop_ancestor(), error.io_error().map(IoError::kind)) {
            (Some(_), _) => Some("it links back to a directory above it"),
            (None, Some(ErrorKind::NotFound)) => Some("it links to nothing that exists"),
            _ => None,
          };

          match (cause, error.path()) {
            (Some(cause), Some(path)) => {
              self.record_unread(path, cause.to_owned());
              continue;
            }
            _ => {
              return Err(XrfError::invalid(format!(
                "Object library {} was not listed: {error}",
                format_path(root)
              )));
            }
          }
        }
      };

      if entry.file_type().is_file()
        && entry
          .path()
          .extension()
          .is_some_and(|extension| extension.eq_ignore_ascii_case(Self::OBJECT_EXTENSION))
      {
        self.entries.push(LevelObjectLibraryEntry::new(root, entry.into_path()));
      }
    }

    Ok(())
  }
}
