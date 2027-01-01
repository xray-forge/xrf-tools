use xray_level_compiler::LevelCompileStepReport;
use xrf_collections::BTreeMap;
use xrf_vfs::XrayLogicalPath;

use crate::level::level_output::LevelOutput;
use crate::record::FileDigest;
use crate::rule::AssetFinding;

/// Output of one level part: gamedata files, and files handed on to later parts.
pub(crate) struct PackedLevel {
  pub(crate) outputs: Vec<LevelOutput>,
  /// Files that only later parts read, by name in the level's directory.
  pub(crate) handed: BTreeMap<String, Vec<u8>>,
  /// Rawdata files it was made from, other than the level's own, with their digests.
  pub(crate) reads: BTreeMap<XrayLogicalPath, FileDigest>,
  /// Parts of the scene that the build left out.
  pub(crate) incomplete: Vec<AssetFinding>,
  /// Compile steps it ran; empty for the build.
  pub(crate) steps: Vec<LevelCompileStepReport>,
}
