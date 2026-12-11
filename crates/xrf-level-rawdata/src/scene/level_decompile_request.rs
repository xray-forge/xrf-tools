use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use xrf_editable_level::EditableLevelFile;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{HostLinkPolicy, WrittenFiles, format_path};

use crate::provenance::level_scene_provenance::LevelSceneProvenance;
use crate::scene::level_decompile_options::LevelDecompileOptions;
use crate::scene::level_decompile_sources::LevelDecompileSources;
use crate::scene::level_source_file::LevelSourceFile;
use crate::surfaces::level_surface_inference::LevelSurfaceInference;
use crate::surfaces::level_surfaces::LevelSurfaces;

/// A front-end's request to decompile a level into a scene on disk; [`Self::get_options`] and the root getters resolve
/// the defaults as the SDK lays out a level and its rawdata.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelDecompileRequest {
  /// The compiled level's directory, `<gamedata>/levels/<level>`.
  pub source: PathBuf,
  /// The scene's main file, `<rawdata>/levels/<name>.level`; its name is the level's.
  pub destination: PathBuf,
  /// The objects root the scene's objects are written under; `<rawdata>/objects` beside the scene by default.
  pub objects: Option<PathBuf>,
  /// The game textures root the objects' textures are written under; `<rawdata>/../gamedata/textures` by default.
  pub textures: Option<PathBuf>,
  /// The game spawn whose objects stand in for `level.spawn`'s entities, by name in the level's `gamedata/spawns`;
  /// `all` where that exists by default.
  pub game_spawn: Option<String>,
  pub surfaces: LevelSurfaces,
  /// The game material library; the level's gamedata's `gamemtl.xr` where it exists by default.
  pub game_materials: Option<PathBuf>,
  /// The compiler shader library; the level's gamedata's `shaders_xrlc.xr` where it exists by default.
  pub compiler_shaders: Option<PathBuf>,
  /// Object library roots, such as an SDK's `rawdata/objects`: the static geometry's placed objects, its trees and the
  /// level's detail models are looked up among their objects, and their surfaces break ties between compiler shaders.
  pub libraries: Vec<PathBuf>,
  /// Whether existing files are overwritten and an earlier decompile's stale parts and objects removed. Unforced, an
  /// existing scene or level object is refused before the level is read.
  pub is_forced: bool,
  /// What the writes do with a link already below the scene's directory or a root: followed by default.
  #[serde(skip)]
  #[cfg_attr(feature = "typescript-bindings", specta(skip))]
  pub link_policy: HostLinkPolicy,
}

impl LevelDecompileRequest {
  /// The game spawn a new game starts from, which a decompile reads by default.
  pub const DEFAULT_GAME_SPAWN: &'static str = "all";

  /// The decompile options of this request.
  ///
  /// # Errors
  ///
  /// Returns an error when the destination names no `.level` file.
  pub fn get_options(&self) -> XrfResult<LevelDecompileOptions> {
    Ok(LevelDecompileOptions {
      name: self.get_level_name()?,
      surfaces: self.surfaces,
      libraries: self.libraries.clone(),
    })
  }

  /// What the level is decompiled from, every default resolved: its directory's files, and the game spawn and libraries
  /// beside it.
  ///
  /// # Errors
  ///
  /// Returns an error when a library or game spawn named does not exist, or a file cannot be read.
  pub fn read_sources(&self) -> XrfResult<LevelDecompileSources> {
    let gamedata: PathBuf = self.get_gamedata();
    // A library named must exist; one by default is taken where the level's gamedata holds it.
    let library = |named: &Option<PathBuf>, file: &str| -> XrfResult<Option<LevelSourceFile>> {
      match named {
        Some(path) if path.is_file() => Some(path.clone()),
        Some(path) => return Err(XrfError::not_found(format!("{} does not exist", format_path(path)))),
        None => Some(gamedata.join(file)).filter(|path| path.is_file()),
      }
      .map(|path| LevelSourceFile::read_from_path(&path))
      .transpose()
    };

    Ok(LevelDecompileSources {
      game_spawn: self
        .get_game_spawn()?
        .map(|path| LevelSourceFile::read_from_path(&path))
        .transpose()?,
      game_materials: library(&self.game_materials, LevelSurfaceInference::GAME_MATERIALS_FILE)?,
      compiler_shaders: library(&self.compiler_shaders, LevelSurfaceInference::COMPILER_SHADERS_FILE)?,
      ..LevelDecompileSources::read_from_directory(&self.source)?
    })
  }

  /// What the decompile owns beside the scene: its main file, its sidecar, and its part directory, whose files refuse
  /// an unforced run; a forced run removes only the stale ones the editor reads as parts.
  ///
  /// # Errors
  ///
  /// Returns an error when the destination names no `.level` file.
  pub fn get_scene_outputs(&self) -> XrfResult<WrittenFiles> {
    let name: String = self.get_level_name()?;
    let directory: &Path = self.destination.parent().unwrap_or_else(|| Path::new(""));
    let mut outputs: WrittenFiles = WrittenFiles::new(directory).with_family(&format!("{name}/"));

    for path in [
      self.destination.clone(),
      LevelSceneProvenance::sidecar_path(&self.destination),
    ] {
      if let Some(file_name) = path.file_name() {
        outputs = outputs.with_file(&file_name.to_string_lossy());
      }
    }

    Ok(outputs)
  }

  /// What the decompile may write under the objects root: the level's objects and sidecars, `levels\<name>\<name>_*`.
  /// The SDK names its own objects there the same way, so a forced run removes only those a decompile's sidecar marks.
  ///
  /// # Errors
  ///
  /// Returns an error when the destination names no `.level` file.
  pub fn get_object_outputs(&self) -> XrfResult<WrittenFiles> {
    let name: String = self.get_level_name()?;

    Ok(WrittenFiles::new(&self.get_objects_root()).with_family(&format!("levels/{name}/{name}_")))
  }

  /// The objects root: the one named, else `<rawdata>/objects`, where the SDK's `fs.ltx` puts `$objects$`.
  pub fn get_objects_root(&self) -> PathBuf {
    self
      .objects
      .clone()
      .unwrap_or_else(|| self.get_rawdata().join("objects"))
  }

  /// The game textures root: the one named, else `<rawdata>/../gamedata/textures`, where the SDK's `fs.ltx` puts
  /// `$game_textures$`.
  pub fn get_textures_root(&self) -> PathBuf {
    self
      .textures
      .clone()
      .unwrap_or_else(|| self.get_rawdata().join("..").join("gamedata").join("textures"))
  }

  /// The level's name, the destination's file stem.
  ///
  /// # Errors
  ///
  /// Returns an error when the destination does not end in `.level`.
  pub fn get_level_name(&self) -> XrfResult<String> {
    self
      .destination
      .extension()
      .filter(|extension| extension.eq_ignore_ascii_case(EditableLevelFile::EXTENSION))
      .and(self.destination.file_stem())
      .and_then(|stem| stem.to_str())
      .filter(|stem| !stem.is_empty())
      .map(str::to_owned)
      .ok_or_else(|| {
        XrfError::invalid(format!(
          "{} does not name a .{} file",
          format_path(&self.destination),
          EditableLevelFile::EXTENSION
        ))
      })
  }

  /// The `gamedata` directory holding `levels\<level>`, named by the source's parents where it has them.
  fn get_gamedata(&self) -> PathBuf {
    match self.source.parent().and_then(Path::parent) {
      Some(gamedata) if !gamedata.as_os_str().is_empty() => gamedata.to_path_buf(),
      _ => self.source.join("..").join(".."),
    }
  }

  /// The game spawn named in the level's gamedata, `spawns/<name>.spawn`. Without a name, `all.spawn` where it exists,
  /// else none.
  ///
  /// # Errors
  ///
  /// Returns an error when the one named does not exist.
  pub(crate) fn get_game_spawn(&self) -> XrfResult<Option<PathBuf>> {
    let name: Option<&str> = self.game_spawn.as_deref();
    let path: PathBuf = self
      .get_gamedata()
      .join("spawns")
      .join(format!("{}.spawn", name.unwrap_or(Self::DEFAULT_GAME_SPAWN)));

    match (path.is_file(), name) {
      (true, _) => Ok(Some(path)),
      (false, None) => Ok(None),
      (false, Some(_)) => Err(XrfError::not_found(format!("{} does not exist", format_path(&path)))),
    }
  }

  /// The rawdata directory holding the scene's `levels` directory.
  fn get_rawdata(&self) -> PathBuf {
    let named = |path: &&Path| !path.as_os_str().is_empty();

    match self.destination.parent().filter(named) {
      Some(levels) => match levels.parent().filter(named) {
        Some(rawdata) => rawdata.to_path_buf(),
        None => levels.join(".."),
      },
      None => PathBuf::from(".."),
    }
  }
}
