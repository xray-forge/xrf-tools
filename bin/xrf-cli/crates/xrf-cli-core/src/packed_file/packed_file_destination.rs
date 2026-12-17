use std::path::{Path, PathBuf};

use xrf_error::{XrfError, XrfResult};
use xrf_fs::{StagedFile, format_path};

/// Where a packed-file command writes: refused while it is there unless the caller forced it, and replaced only once
/// the new one is complete, so a source that cannot be read leaves the old output standing.
pub(crate) struct PackedFileDestination;

impl PackedFileDestination {
  /// Refuses `dest` when it is already there and the caller did not force replacing it.
  ///
  /// # Errors
  ///
  /// Returns an already-exists error naming `--force`.
  pub(crate) fn require_free(dest: &Path, is_forced: bool) -> XrfResult {
    if dest.exists() && !is_forced {
      return Err(XrfError::io(
        format!("{} already exists, use --force to replace it", format_path(dest)),
        std::io::ErrorKind::AlreadyExists,
      ));
    }

    Ok(())
  }

  /// Writes a directory at `dest` through `export`: straight into it where nothing is there, else into a staged sibling
  /// that replaces the old directory once complete. Answers what `export` answered.
  ///
  /// # Errors
  ///
  /// Returns an error when the export fails, or the old directory cannot be replaced.
  pub(crate) fn write_directory<R>(dest: &Path, export: impl FnOnce(&Path) -> XrfResult<R>) -> XrfResult<R> {
    if !dest.exists() {
      return export(dest);
    }

    let staged: PathBuf = StagedFile::name_sibling(dest, "staged")?;
    let exported: R = match export(&staged) {
      Ok(exported) => exported,
      Err(error) => {
        let _ = xrf_fs::remove_dir_all(&staged);

        return Err(error);
      }
    };

    if dest.is_dir() {
      xrf_fs::remove_dir_all(dest)?;
    } else {
      xrf_fs::remove_file(dest)?;
    }

    xrf_fs::rename(&staged, dest)?;

    Ok(exported)
  }
}
