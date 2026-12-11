use std::path::Path;

use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;

use crate::record::{BuildRecord, RawdataRecord};
use crate::tree::AssetTree;

/// The two trees of a compile, opened and told apart: the rawdata it reads and the gamedata it writes, with what the
/// last compile into that gamedata recorded.
pub(crate) struct CompileTrees {
  pub(crate) source: AssetTree,
  pub(crate) gamedata: AssetTree,
  /// None where nothing was compiled into the gamedata.
  pub(crate) record: Option<BuildRecord>,
}

impl CompileTrees {
  /// The rawdata at `rawdata`, which a decompile wrote, and the gamedata at `gamedata`, a new directory or one an earlier
  /// compile wrote.
  ///
  /// # Errors
  ///
  /// Returns an error when the two overlap, `rawdata` is no tree a decompile wrote or one of a later version,
  /// `gamedata` holds files no compile wrote, or a tree or record cannot be read.
  pub(crate) fn open(rawdata: &Path, gamedata: &Path) -> XrfResult<Self> {
    AssetTree::ensure_apart(rawdata, gamedata)?;

    // Nothing of the record is an input: it tells a tree of rawdata, in a form this version knows, from any other
    // directory.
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
