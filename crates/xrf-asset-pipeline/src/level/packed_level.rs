use std::collections::{BTreeMap, BTreeSet};

use xrf_vfs::XrayLogicalPath;

use crate::level::level_output::LevelOutput;
use crate::rule::AssetRefusal;

/// What one part of a level gives: files of the gamedata, and files handed on to the parts after it.
pub(crate) struct PackedLevel {
  pub(crate) outputs: Vec<LevelOutput>,
  /// The files only later parts read, by their names in the level's directory.
  pub(crate) handed: BTreeMap<String, Vec<u8>>,
  /// The files of rawdata it was made from beside the level's own.
  pub(crate) reads: BTreeSet<XrayLogicalPath>,
  /// What of the scene the build left out.
  pub(crate) incomplete: Vec<AssetRefusal>,
}
