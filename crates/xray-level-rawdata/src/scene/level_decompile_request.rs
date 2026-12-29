use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use xray_editable_level::EditableLevelFile;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{HostLinkPolicy, WrittenFiles, format_path};

use crate::provenance::level_scene_provenance::LevelSceneProvenance;
use crate::scene::level_decompile_options::LevelDecompileOptions;
use crate::scene::level_decompile_sources::LevelDecompileSources;
use crate::scene::level_source_file::LevelSourceFile;
use crate::surfaces::level_surface_inference::LevelSurfaceInference;
use crate::surfaces::level_surfaces::LevelSurfaces;

/// Request to decompile a level into a scene on disk, with defaults that follow the SDK's directory layout.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelDecompileRequest {
  /// Directory of the compiled level, `<gamedata>/levels/<level>`.
  pub source: PathBuf,
  /// Main file of the scene, `<rawdata>/levels/<name>.level`, which names the level.
  pub destination: PathBuf,
  /// Root the scene's objects are written under, by default `<rawdata>/objects`.
  pub objects: Option<PathBuf>,
  /// Game textures root the scene's textures are written under, by default `<rawdata>/../gamedata/textures`.
  pub textures: Option<PathBuf>,
  /// Name of the game spawn in `gamedata/spawns` that replaces the entities of `level.spawn`, by default `all` where it
  /// exists.
  pub game_spawn: Option<String>,
  pub surfaces: LevelSurfaces,
  /// Game material library, by default the `gamemtl.xr` of the level's gamedata where it exists.
  pub game_materials: Option<PathBuf>,
  /// Compiler shader library, by default the `shaders_xrlc.xr` of the level's gamedata where it exists.
  pub compiler_shaders: Option<PathBuf>,
  /// Object library roots, such as an SDK's `rawdata/objects` ([`LevelDecompileOptions::libraries`]).
  pub libraries: Vec<PathBuf>,
  /// Whether to overwrite existing files and remove an earlier decompile's stale parts and objects.
  ///
  /// Otherwise an existing scene or level object is refused before the level is read.
  pub is_forced: bool,
  /// Policy for links below the scene's directory or a root, which are followed by default.
  #[serde(skip)]
  #[cfg_attr(feature = "typescript-bindings", specta(skip))]
  pub link_policy: HostLinkPolicy,
}

impl LevelDecompileRequest {
  /// Game spawn read by default, the one a new game starts from.
  pub const DEFAULT_GAME_SPAWN: &'static str = "all";

  /// Returns the decompile options of this request.
  ///
  /// # Errors
  ///
  /// Returns an error when the destination is not a `.level` file.
  pub fn get_options(&self) -> XrfResult<LevelDecompileOptions> {
    Ok(LevelDecompileOptions {
      surfaces: self.surfaces,
      libraries: self.libraries.clone(),
      ..LevelDecompileOptions::new(self.get_level_name()?)
    })
  }

  /// Reads the level's files, and the game spawn and libraries beside it, with every default resolved.
  ///
  /// # Errors
  ///
  /// Returns an error when a named library or game spawn does not exist, or a file cannot be read.
  pub fn read_sources(&self) -> XrfResult<LevelDecompileSources> {
    let gamedata: PathBuf = self.get_gamedata();
    // A named library must exist; a default one is optional.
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

  /// Returns the files the decompile owns beside the scene: its main file, its sidecar and its part directory.
  ///
  /// Any of them refuses an unforced run. A forced run removes only the stale ones the editor reads as parts.
  ///
  /// # Errors
  ///
  /// Returns an error when the destination is not a `.level` file.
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

  /// Returns the files the decompile owns under the objects root: the level's objects and sidecars,
  /// `levels\<name>\<name>_*`.
  ///
  /// The SDK names its own objects there the same way, so a forced run removes only those marked by a decompile's
  /// sidecar.
  ///
  /// # Errors
  ///
  /// Returns an error when the destination is not a `.level` file.
  pub fn get_object_outputs(&self) -> XrfResult<WrittenFiles> {
    let name: String = self.get_level_name()?;

    Ok(WrittenFiles::new(&self.get_objects_root()).with_family(&format!("levels/{name}/{name}_")))
  }

  /// Returns the objects root, by default `<rawdata>/objects`, the SDK's `$objects$`.
  pub fn get_objects_root(&self) -> PathBuf {
    self
      .objects
      .clone()
      .unwrap_or_else(|| self.get_rawdata().join("objects"))
  }

  /// Returns the game textures root, by default `<rawdata>/../gamedata/textures`, the SDK's `$game_textures$`.
  pub fn get_textures_root(&self) -> PathBuf {
    self
      .textures
      .clone()
      .unwrap_or_else(|| self.get_rawdata().join("..").join("gamedata").join("textures"))
  }

  /// Returns the level's name, the file stem of the destination.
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

  /// Returns the `gamedata` directory that holds `levels\<level>`.
  fn get_gamedata(&self) -> PathBuf {
    match self.source.parent().and_then(Path::parent) {
      Some(gamedata) if !gamedata.as_os_str().is_empty() => gamedata.to_path_buf(),
      _ => self.source.join("..").join(".."),
    }
  }

  /// Returns the path of the game spawn, `spawns/<name>.spawn` in the level's gamedata, or of an existing `all.spawn`
  /// where none is named.
  ///
  /// # Errors
  ///
  /// Returns an error when the named one does not exist.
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

  /// Returns the rawdata directory that holds the scene's `levels` directory.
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
