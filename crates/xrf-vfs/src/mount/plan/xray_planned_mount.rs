use std::path::PathBuf;

use xrf_archive::ArchiveDataRoot;
use xrf_error::XrfResult;

use crate::source::{XrayArchiveSource, XrayAssetSource, XrayDirectorySource, XraySourceKind};

/// Source to mount, not yet opened or indexed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct XrayPlannedMount {
  /// Host path of the source.
  pub path: PathBuf,
  /// Logical base the source mounts at, empty for a root.
  pub base: String,
  /// Kind of source to open at this path.
  pub kind: XraySourceKind,
  /// Diagnostic label, such as an `fsgame.ltx` alias.
  pub origin: String,
  /// Logical prefixes this source omits when indexed.
  pub ignored: Vec<String>,
  /// Gamedata location of the installation, which decides the archive entries a lookup can reach.
  pub data_root: ArchiveDataRoot,
}

impl XrayPlannedMount {
  /// Opens the source on this thread, settling interrupted commits found in a directory. Call it only when no commit
  /// can be running.
  ///
  /// # Errors
  ///
  /// Returns an error when the source cannot be opened or indexed.
  pub(crate) fn open(&self) -> XrfResult<Box<dyn XrayAssetSource>> {
    Ok(match self.kind {
      XraySourceKind::Archive => Box::new(XrayArchiveSource::read_within(&self.path, &self.data_root)?),
      XraySourceKind::Directory => Box::new(XrayDirectorySource::read_ignoring(&self.path, &self.ignored)?),
    })
  }

  /// Opens the source while commits may be running, walking a directory in parallel on the caller's pool. Returns
  /// `None` when the directory holds a commit journal, which only [`Self::open`] may settle.
  ///
  /// # Errors
  ///
  /// Returns an error as [`Self::open`] does.
  pub(crate) fn open_unsettled(&self) -> XrfResult<Option<Box<dyn XrayAssetSource>>> {
    match self.kind {
      XraySourceKind::Archive => self.open().map(Some),
      XraySourceKind::Directory => Ok(
        XrayDirectorySource::read_unsettled(&self.path, &self.ignored)?
          .map(|source| -> Box<dyn XrayAssetSource> { Box::new(source) }),
      ),
    }
  }

  /// Returns whether one opened source serves both mounts: the same path and kind and, for an archive, the same data
  /// root.
  pub(crate) fn is_same_source(&self, other: &Self) -> bool {
    self.path == other.path
      && self.kind == other.kind
      && (self.kind != XraySourceKind::Archive || self.data_root == other.data_root)
  }
}
