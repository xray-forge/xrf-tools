use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use xray_editable_level::EditableLevelFile;
use xrf_editor_core::TauriResult;
use xrf_vfs::{XrayMountMode, XrayRoots};

/// Level Editor scene's `.level` on disk, searched from the directory holding it, so a scene opens from any location.
///
/// Its parts are in the directory beside it that has the same name.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SceneSource {
  /// Filesystem path of the `.level` file.
  pub path: String,
}

impl SceneSource {
  /// Directory of a rawdata tree's library objects, beside the `levels` directory holding its scenes.
  pub const OBJECTS_DIRECTORY: &'static str = "objects";

  /// Directory of an SDK's game data, beside its `rawdata`.
  pub const GAME_DATA_DIRECTORY: &'static str = "gamedata";

  /// Returns the scene's name: the file name of the `.level` without its extension.
  ///
  /// # Errors
  ///
  /// Returns an error for a path naming no `.level` file.
  pub fn require_name(&self) -> TauriResult<String> {
    let path: &Path = Path::new(&self.path);
    let is_level: bool = path
      .extension()
      .and_then(OsStr::to_str)
      .is_some_and(|extension| extension.eq_ignore_ascii_case(EditableLevelFile::EXTENSION));

    path
      .file_stem()
      .and_then(OsStr::to_str)
      .filter(|name| is_level && !name.is_empty())
      .map(str::to_owned)
      .ok_or_else(|| format!("Scene '{}' names no .{} file", self.path, EditableLevelFile::EXTENSION))
  }

  /// Returns the directory holding the `.level`, mounted as a loose tree so commits to the scene's files are followed.
  ///
  /// # Errors
  ///
  /// Returns an error for a path without a directory.
  pub fn get_roots(&self) -> TauriResult<XrayRoots> {
    let directory: &Path = Path::new(&self.path)
      .parent()
      .filter(|directory| !directory.as_os_str().is_empty())
      .ok_or_else(|| format!("Scene '{}' lies in no directory", self.path))?;

    Ok(XrayRoots::from_paths(
      [directory.to_path_buf()],
      XrayMountMode::Directory,
    ))
  }

  /// Returns the roots searched for library objects: the directories `given`, in search order, or `objects` beside the
  /// directory holding the `.level`.
  pub fn get_objects_roots(&self, given: Option<Vec<String>>) -> XrayRoots {
    let paths: Vec<PathBuf> = match given {
      Some(given) => given.into_iter().map(PathBuf::from).collect(),
      None => Path::new(&self.path)
        .parent()
        .and_then(Path::parent)
        .map(|rawdata| rawdata.join(Self::OBJECTS_DIRECTORY))
        .into_iter()
        .collect(),
    };

    XrayRoots::from_paths(paths, XrayMountMode::Directory)
  }

  /// Returns the roots searched for textures and shaders: the roots `given`, or the SDK's `gamedata` beside the
  /// `rawdata` holding the scene's `levels`. Empty when neither exists.
  pub fn get_game_roots(&self, given: Option<XrayRoots>) -> XrayRoots {
    given.unwrap_or_else(|| {
      XrayRoots::from_paths(
        Path::new(&self.path)
          .parent()
          .and_then(Path::parent)
          .and_then(Path::parent)
          .map(|beside| beside.join(Self::GAME_DATA_DIRECTORY))
          .filter(|game_data| game_data.is_dir()),
        XrayMountMode::Directory,
      )
    })
  }
}
