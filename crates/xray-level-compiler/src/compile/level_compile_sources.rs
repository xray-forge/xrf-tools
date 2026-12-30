use xrf_collections::BTreeMap;
use xrf_fs::FileSource;

/// Files a level compiles from, held in memory or read through a [`FileSource`].
pub struct LevelCompileSources<'a> {
  /// Level's name in the report.
  pub level: String,
  /// Level's files by path in its directory with `/` separators: the output of `xray-level build`, and an existing
  /// `level.ai` whose identity the AI step keeps.
  pub files: BTreeMap<String, Vec<u8>>,
  /// Bytes of `shaders_xrlc.xr`, needed by every step except an AI map with no covers.
  pub compiler_shaders: Option<Vec<u8>>,
  /// Textures (`$game_textures$`), each `.thm` and image read by name when a step needs it.
  pub textures: &'a dyn FileSource,
}
