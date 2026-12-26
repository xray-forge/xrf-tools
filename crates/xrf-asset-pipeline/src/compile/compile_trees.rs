use std::path::Path;

use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;

use crate::record::{BuildRecord, RawdataRecord};
use crate::tree::AssetTree;

/// The two trees of a compile, the rawdata it reads and the gamedata it writes, with the record of the last compile.
pub(crate) struct CompileTrees {
  pub(crate) source: AssetTree,
  pub(crate) gamedata: AssetTree,
  /// Record of the last compile into the gamedata; `None` before the first.
  pub(crate) record: Option<BuildRecord>,
}

impl CompileTrees {
  /// Opens the rawdata that a decompile wrote and the gamedata, a new directory or one that an earlier compile wrote.
  ///
  /// # Errors
  ///
  /// Returns an error when the two overlap, no decompile of this or an earlier version wrote `rawdata`, `gamedata` has
  /// files that no compile wrote, or a tree or record cannot be read.
  pub(crate) fn open(rawdata: &Path, gamedata: &Path) -> XrfResult<Self> {
    AssetTree::ensure_apart(rawdata, gamedata)?;

    // The record is not an input. It only shows that the directory is rawdata in a form this version knows.
    if RawdataRecord::read(rawdata)?.is_none() {
      return Err(XrfError::not_found(format!(
        "{} holds no {}, so it is no rawdata a decompile wrote",
        format_path(rawdata),
        RawdataRecord::FILE_NAME
      )));
    }

    Ok(Self {
      source: AssetTree::open(rawdata)?,
      gamedata: AssetTree::open_destination(gamedata, BuildRecord::FILE_NAME)?,
      record: BuildRecord::read(gamedata)?,
    })
  }
}
