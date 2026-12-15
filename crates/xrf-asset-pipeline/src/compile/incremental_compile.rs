use xrf_collections::{HashMap, HashSet};
use xrf_error::XrfResult;
use xrf_vfs::XrayLogicalPath;

use crate::compile::compile_selection::CompileSelection;
use crate::compile::compiled_unit::CompiledUnit;
use crate::compile::recorded_unit::RecordedUnit;
use crate::record::{BuildFile, BuildRecord, BuildUnit, FileDigest, RecordPath};
use crate::rule::AssetRefusal;
use crate::tree::AssetTree;

/// What a compile does with each unit against the one before it into the same gamedata: builds it, leaves it as that
/// compile built it, or names it stale.
///
/// A unit is up to date where its rule version, every file it read or used, and every file it wrote are as the earlier
/// record says. A selected unit is built, unless `reuse` leaves it up to date; one not selected is never built, so it is
/// left up to date or named stale.
pub(crate) struct IncrementalCompile<'a> {
  /// None where the gamedata was never compiled.
  pub(crate) record: Option<&'a BuildRecord>,
  pub(crate) source: &'a AssetTree,
  pub(crate) gamedata: &'a AssetTree,
  pub(crate) selection: CompileSelection,
  /// Leave a selected unit that is up to date, as `dev` does; `release` builds every one.
  pub(crate) reuse: bool,
}

impl IncrementalCompile<'_> {
  /// What becomes of `recorded`, which `build` builds where it is to be. `given` names the digests of the files this
  /// compile gives: gamedata files, and those handed on.
  ///
  /// # Errors
  ///
  /// Returns an error when a file cannot be read, or `build` fails.
  pub(crate) fn settle(
    &self,
    recorded: &RecordedUnit<'_>,
    given: &HashMap<RecordPath, FileDigest>,
    build: impl FnOnce() -> XrfResult<CompiledUnit>,
  ) -> XrfResult<CompiledUnit> {
    let selected: bool = self.selection.contains(recorded.unit);

    if selected && !self.reuse {
      return build();
    }

    match self.check(recorded, given)? {
      CompiledUnit::Stale { .. } if selected => build(),
      settled => Ok(settled),
    }
  }

  /// Whether [`Self::settle`] is to build `recorded`, `given` naming the files it would be built from.
  ///
  /// # Errors
  ///
  /// Returns an error when a file cannot be read.
  pub(crate) fn is_built(
    &self,
    recorded: &RecordedUnit<'_>,
    given: &HashMap<RecordPath, FileDigest>,
  ) -> XrfResult<bool> {
    Ok(
      self.selection.contains(recorded.unit)
        && (!self.reuse || matches!(self.check(recorded, given)?, CompiledUnit::Stale { .. })),
    )
  }

  /// `recorded` as the earlier compile left it: up to date, or stale naming the first thing that changed.
  fn check(&self, recorded: &RecordedUnit<'_>, given: &HashMap<RecordPath, FileDigest>) -> XrfResult<CompiledUnit> {
    let Some(unit) = self.record.and_then(|record| record.units.get(&recorded.key)) else {
      return Ok(Self::stale(recorded, "it was never compiled", None));
    };
    let stale = |reason: String| Ok(Self::stale(recorded, reason, Some(unit)));

    if unit.version != recorded.version {
      return stale(format!(
        "its rule changed, from version {} to {}",
        unit.version, recorded.version
      ));
    }

    let read: HashSet<&RecordPath> = unit.reads.iter().map(|file| &file.path).collect();

    if let Some(path) = recorded
      .files
      .iter()
      .find(|path| !read.contains(&RecordPath::from(*path)))
    {
      return stale(format!("{path} is new"));
    }

    for file in &unit.reads {
      match Self::digest(self.source, file)? {
        Some(digest) if digest == file.sha256 => {}
        Some(_) => return stale(format!("{} changed", file.path)),
        None => return stale(format!("{} is gone", file.path)),
      }
    }

    if let Some(file) = unit
      .uses
      .iter()
      .find(|file| given.get(&file.path) != Some(&file.sha256))
    {
      return stale(format!("{} changed", file.path));
    }

    for file in &unit.writes {
      if Self::digest(self.gamedata, file)? != Some(file.sha256) {
        return stale(format!("{} changed in the gamedata since it was compiled", file.path));
      }
    }

    Ok(CompiledUnit::Current(unit.clone()))
  }

  fn stale(recorded: &RecordedUnit<'_>, reason: impl Into<String>, record: Option<&BuildUnit>) -> CompiledUnit {
    CompiledUnit::Stale {
      finding: AssetRefusal::new(&recorded.unit.asset, reason),
      record: record.cloned(),
    }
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
