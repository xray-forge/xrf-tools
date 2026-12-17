use std::path::PathBuf;

use xrf_archive::ArchiveDataRoot;
use xrf_error::XrfResult;

use crate::source::{XrayArchiveSource, XrayAssetSource, XrayDirectorySource, XraySourceKind};

/// One source to mount before it is opened or indexed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct XrayPlannedMount {
  /// Where the source lives.
  pub path: PathBuf,
  /// Logical base the source mounts at, empty for a root.
  pub base: String,
  /// Source implementation to construct for this path.
  pub kind: XraySourceKind,
  /// Caller-supplied diagnostic label, such as an `fsgame.ltx` alias.
  pub origin: String,
  /// Logical prefixes this source omits when indexed.
  pub ignored: Vec<String>,
  /// Gamedata location of the declaring installation, which decides what of an archive is reachable.
  pub data_root: ArchiveDataRoot,
}

impl XrayPlannedMount {
  /// Opens the source on this thread alone, settling any commit cut short in a directory, which only a caller no commit
  /// runs beside may do.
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

  /// Opens the source beside whatever else runs, a directory walked in parallel on the caller's pool; `None` where only
  /// [`Self::open`] may, a commit's journal standing in it.
  ///
  /// # Errors
  ///
  /// As [`Self::open`].
  pub(crate) fn open_unsettled(&self) -> XrfResult<Option<Box<dyn XrayAssetSource>>> {
    match self.kind {
      XraySourceKind::Archive => self.open().map(Some),
      XraySourceKind::Directory => Ok(
        XrayDirectorySource::read_unsettled(&self.path, &self.ignored)?
          .map(|source| -> Box<dyn XrayAssetSource> { Box::new(source) }),
      ),
    }
  }

  /// Whether one opened source serves both: the same path read as the same kind and, for an archive, under the same data
  /// root.
  pub(crate) fn is_same_source(&self, other: &Self) -> bool {
    self.path == other.path
      && self.kind == other.kind
      && (self.kind != XraySourceKind::Archive || self.data_root == other.data_root)
  }
}
