use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;

use crate::scene::level_scene_decompiler::LevelSceneDecompiler;
use crate::scene::level_source_file::LevelSourceFile;

/// Everything a level's decompile reads but the object library, held in memory, so a level may come from a directory,
/// an archive or anything else.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LevelDecompileSources {
  /// The level's name as its directory has it, which the game spawn knows it by.
  pub level: String,
  /// The level's files by their paths in its directory, `/` between directories. Those the decompile does not read
  /// ([`LevelSceneDecompiler::is_source_file`]) are left aside.
  pub files: BTreeMap<String, Vec<u8>>,
  /// A game spawn (`all.spawn`) whose objects on this level stand in for `level.spawn`'s entities.
  pub game_spawn: Option<LevelSourceFile>,
  /// The game material library (`gamemtl.xr`) naming the collision form's materials.
  pub game_materials: Option<LevelSourceFile>,
  /// The compiler shader library (`shaders_xrlc.xr`) the inferred compiler shaders are chosen from.
  pub compiler_shaders: Option<LevelSourceFile>,
}

impl LevelDecompileSources {
  /// The files of the level in `directory` that a decompile reads, with no game spawn or library.
  ///
  /// # Errors
  ///
  /// Returns an error when the directory names no level, or it or a file of it cannot be read.
  pub fn read_from_directory(directory: &Path) -> XrfResult<Self> {
    let level: &str = directory
      .file_name()
      .and_then(|name| name.to_str())
      .ok_or_else(|| XrfError::invalid(format!("{} names no level", format_path(directory))))?;
    let mut files: BTreeMap<String, Vec<u8>> = BTreeMap::new();

    for name in LevelSceneDecompiler::list_source_files(directory)? {
      let path: PathBuf = directory.join(&name);
      let bytes: Vec<u8> = std::fs::read(&path)
        .map_err(|error| XrfError::io(format!("{} was not read: {error}", format_path(&path)), error.kind()))?;

      files.insert(name, bytes);
    }

    Ok(Self {
      level: level.to_owned(),
      files,
      ..Self::default()
    })
  }
}
