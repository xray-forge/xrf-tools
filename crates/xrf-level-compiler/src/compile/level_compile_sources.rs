use std::collections::BTreeMap;

use xrf_fs::FileSource;

/// What a level's compile reads, held or handed over: the level's files as its build made them, the compiler shader
/// library, and the textures, read by name as a step needs each. A level may so come from a directory, from memory, or
/// from a tree that keeps account of every texture read.
pub struct LevelCompileSources<'a> {
  /// The level's name, which its report knows it by.
  pub level: String,
  /// The level's files by their paths in its directory, `/` between directories: what `level build` made, and a
  /// `level.ai` whose identity the AI step keeps.
  pub files: BTreeMap<String, Vec<u8>>,
  /// The compiler shader library, `shaders_xrlc.xr`, which every step but an AI map with no covers reads.
  pub compiler_shaders: Option<Vec<u8>>,
  /// The textures (`$game_textures$`), each `.thm` and image read by its name.
  pub textures: &'a dyn FileSource,
}
