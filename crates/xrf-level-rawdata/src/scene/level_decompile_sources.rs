use std::path::{Path, PathBuf};

use xrf_collections::BTreeMap;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;

use crate::scene::level_scene_decompiler::LevelSceneDecompiler;
use crate::scene::level_source_file::LevelSourceFile;

/// Inputs of a level decompile except the object library, held in memory, so they can come from a directory or an
/// archive.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LevelDecompileSources {
  /// Name of the level's directory, by which the game spawn knows the level.
  pub level: String,
  /// Files of the level by path in its directory, separated by `/`.
  ///
  /// Those the decompile does not read ([`LevelSceneDecompiler::is_source_file`]) are ignored.
  pub files: BTreeMap<String, Vec<u8>>,
  /// Game spawn (`all.spawn`) whose objects on this level replace the entities of `level.spawn`.
  pub game_spawn: Option<LevelSourceFile>,
  /// Game material library (`gamemtl.xr`), which names the collision form's materials.
  pub game_materials: Option<LevelSourceFile>,
  /// Compiler shader library (`shaders_xrlc.xr`), from which compiler shaders are inferred.
  pub compiler_shaders: Option<LevelSourceFile>,
}

impl LevelDecompileSources {
  /// Reads the files a decompile needs from a level's directory, without a game spawn or libraries.
  ///
  /// # Errors
  ///
  /// Returns an error when the path has no directory name, or the directory or a file in it cannot be read.
  pub fn read_from_directory(directory: &Path) -> XrfResult<Self> {
    let level: &str = directory
      .file_name()
      .and_then(|name| name.to_str())
      .ok_or_else(|| XrfError::invalid(format!("{} names no level", format_path(directory))))?;
    let mut files: BTreeMap<String, Vec<u8>> = BTreeMap::new();

    for name in LevelSceneDecompiler::list_source_files(directory)? {
      let path: PathBuf = directory.join(&name);
      let bytes: Vec<u8> = xrf_fs::read(&path)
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
