use xrf_collections::{HashMap, HashSet};
use xrf_error::XrfResult;
use xrf_vfs::XrayLogicalPath;

use crate::compile::compile_unit::CompileUnit;
use crate::record::{BuildFile, BuildRecord, BuildUnit, FileDigest, RecordPath};
use crate::tree::AssetTree;

/// What an earlier compile into the same gamedata left, by which a `dev` compile takes a unit as it stands rather than
/// building it again: one whose rule version, inputs and outputs are all as that compile recorded them.
pub(crate) struct EarlierBuild<'a> {
  /// None where every unit is to be built: a `release` compile, or a gamedata never compiled.
  record: Option<BuildRecord>,
  source: &'a AssetTree,
  gamedata: &'a AssetTree,
}

impl<'a> EarlierBuild<'a> {
  pub(crate) fn new(record: Option<BuildRecord>, source: &'a AssetTree, gamedata: &'a AssetTree) -> Self {
    Self {
      record,
      source,
      gamedata,
    }
  }

  /// The record of `planned` the earlier compile left, where it still holds: the same rule version, every file of the
  /// unit among what it read, every file it read of the same content (`known` naming digests already taken), every
  /// gamedata file it used as this compile gives it (`given`), and every file it wrote still in the gamedata as written.
  ///
  /// # Errors
  ///
  /// Returns an error when a file there cannot be read.
  pub(crate) fn find_current(
    &self,
    planned: &CompileUnit,
    known: &HashMap<RecordPath, FileDigest>,
    given: &HashMap<RecordPath, FileDigest>,
  ) -> XrfResult<Option<BuildUnit>> {
    let Some(unit) = self
      .record
      .as_ref()
      .and_then(|record| record.units.get(&planned.unit.to_string()))
    else {
      return Ok(None);
    };

    if unit.version != planned.unit.rule.get_version() {
      return Ok(None);
    }

    let read: HashSet<&RecordPath> = unit.reads.iter().map(|file| &file.path).collect();

    if !planned.files.iter().all(|path| read.contains(&RecordPath::from(path))) {
      return Ok(None);
    }

    for file in &unit.reads {
      let current: Option<FileDigest> = match known.get(&file.path) {
        Some(digest) => Some(*digest),
        None => Self::digest(self.source, file)?,
      };

      if current != Some(file.sha256) {
        return Ok(None);
      }
    }

    if !unit.uses.iter().all(|file| given.get(&file.path) == Some(&file.sha256)) {
      return Ok(None);
    }

    for file in &unit.writes {
      if Self::digest(self.gamedata, file)? != Some(file.sha256) {
        return Ok(None);
      }
    }

    Ok(Some(unit.clone()))
  }

  /// The digest of the file `tree` holds where `file` stood, if it holds one.
  fn digest(tree: &AssetTree, file: &BuildFile) -> XrfResult<Option<FileDigest>> {
    Ok(
      tree
        .read(&XrayLogicalPath::from(&file.path))?
        .map(|bytes| FileDigest::of(&bytes)),
    )
  }
}
