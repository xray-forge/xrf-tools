use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use xrf_fs::WrittenFiles;

use crate::build::level_build_export::LevelBuildExport;
use crate::build::level_build_impostor_limit::LevelBuildImpostorLimit;
use crate::level_scene_exporter::LevelSceneExporter;
use crate::parts::level_breakable_conversion::LevelBreakableConversion;

/// Request to build a scene into a level directory: the game files always, and the level compiler's files where the
/// game material library is named.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelBuildRequest {
  /// Main file of the scene, `<name>.level`; its parts are in the directory `<name>` beside it.
  pub source: PathBuf,
  /// Level directory to write the files into.
  pub destination: PathBuf,
  /// Objects roots (`$objects$`), searched in order; empty for the default of [`Self::get_objects_roots`].
  pub objects: Vec<PathBuf>,
  /// Game material library, `gamemtl.xr`; `None` skips the level compiler's files.
  pub game_materials: Option<PathBuf>,
  /// Textures root (`$game_textures$`) of the details' textures and the impostors' strips; `None` for the default of
  /// [`Self::get_textures_root`].
  pub textures: Option<PathBuf>,
  pub impostor_limit: LevelBuildImpostorLimit,
  /// Whether the build replaces its files in the directory and removes stale ones, instead of refusing them.
  pub is_forced: bool,
}

impl LevelBuildRequest {
  /// Objects directory of a rawdata tree, beside the `levels` directory holding its scenes.
  pub const OBJECTS_DIRECTORY: &'static str = "objects";
  /// File name of the engine shader library in gamedata.
  pub const SHADERS_FILE_NAME: &'static str = "shaders.xr";

  /// Returns the files the build owns in its destination: the game files, and where game materials are named, the level
  /// compiler's files and the breakable parts.
  pub fn get_outputs(&self) -> WrittenFiles {
    let outputs: WrittenFiles = WrittenFiles::new(&self.destination).with_files(LevelSceneExporter::FILE_NAMES);

    match self.game_materials {
      Some(_) => outputs
        .with_files(LevelBuildExport::FILE_NAMES)
        .with_family(LevelBreakableConversion::FAMILY),
      None => outputs,
    }
  }

  /// Returns the named objects roots, else `<rawdata>/objects` beside the scene's `levels` directory if it exists, as
  /// the SDK's `fs.ltx` lays them out.
  pub fn get_objects_roots(&self) -> Vec<PathBuf> {
    if !self.objects.is_empty() {
      return self.objects.clone();
    }

    self
      .get_rawdata()
      .map(|rawdata| rawdata.join(Self::OBJECTS_DIRECTORY))
      .filter(|objects| objects.is_dir())
      .into_iter()
      .collect()
  }

  /// Returns the named textures root, else `<rawdata>/../gamedata/textures`, as the SDK's `fs.ltx` lays it out.
  pub fn get_textures_root(&self) -> PathBuf {
    self.textures.clone().unwrap_or_else(|| {
      self
        .get_rawdata()
        .map_or_else(|| self.source.join("..").join(".."), Path::to_path_buf)
        .join("..")
        .join("gamedata")
        .join("textures")
    })
  }

  /// Returns the path of `shaders.xr` in the gamedata directory holding the textures root.
  pub fn get_shaders_path(&self) -> PathBuf {
    self.get_textures_root().join("..").join(Self::SHADERS_FILE_NAME)
  }

  /// Returns the rawdata directory holding the scene's `levels` directory, if the scene's path names one.
  fn get_rawdata(&self) -> Option<&Path> {
    self
      .source
      .parent()
      .and_then(Path::parent)
      .filter(|rawdata| !rawdata.as_os_str().is_empty())
  }
}
