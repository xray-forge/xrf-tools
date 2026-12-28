use xray_editable_level::EditableLevelPart;
use xray_level::LevelFile;
use xray_level_rawdata::LevelSceneProvenance;
use xrf_error::{XrfError, XrfResult};
use xrf_vfs::XrayLogicalPath;

/// Paths of a level in the two trees. A unit names a level by its gamedata directory, such as `levels/jupiter`.
///
/// Rawdata keeps the scene where the SDK does: `levels/jupiter.level` with its sidecar, the parts in `levels/jupiter/`,
/// the objects in `objects/levels/jupiter/`, and their impostor strips under `textures/lod/`. The level's own textures,
/// which its compile finds before the tree's, are in `levels/jupiter/textures/`.
pub(crate) struct LevelPaths;

impl LevelPaths {
  const ROOT: &'static str = "levels\\";
  const OBJECTS_ROOT: &'static str = "objects\\levels\\";

  /// Directory of a level's own textures, below its parts.
  const OWN_TEXTURES: &'static str = "textures";

  /// Start of the impostor strip names of level objects. A strip is named by the object's reference, with directories
  /// joined by `_`.
  const STRIP_PREFIX: &'static str = "textures\\lod\\lod_levels_";

  const SCENE_SUFFIX: &'static str = ".level";
  const OBJECT_SUFFIX: &'static str = ".object";
  const STRIP_SUFFIX: &'static str = ".dds";

  /// Finds the level whose directory contains the gamedata file at `path`, at any depth.
  pub(crate) fn find_of_gamedata(path: &XrayLogicalPath) -> Option<XrayLogicalPath> {
    let (name, _) = path.as_str().strip_prefix(Self::ROOT)?.split_once('\\')?;

    Self::get_level(name)
  }

  /// Finds the level whose main file, `levels/<name>/level`, is at `path`. This file marks a directory as a level's.
  pub(crate) fn find_of_level_file(path: &XrayLogicalPath) -> Option<XrayLogicalPath> {
    Self::find_of_gamedata(path).filter(|level| Self::get_level_file(level).is_ok_and(|file| file == *path))
  }

  /// Finds the level that the rawdata file at `path` is a source of.
  pub(crate) fn find_of_source(path: &XrayLogicalPath) -> Option<XrayLogicalPath> {
    let described: &str = path
      .as_str()
      .strip_suffix(LevelSceneProvenance::SIDECAR_SUFFIX)
      .unwrap_or(path.as_str());

    if let Some(below) = described.strip_prefix(Self::ROOT) {
      return match below.split_once('\\') {
        None => Self::get_level(below.strip_suffix(Self::SCENE_SUFFIX)?),
        Some((name, file)) if described == path.as_str() && Self::is_scene_file(file) => Self::get_level(name),
        Some(_) => None,
      };
    }

    if let Some(below) = described.strip_prefix(Self::OBJECTS_ROOT) {
      let (name, object) = below.split_once('\\')?;

      return object
        .ends_with(Self::OBJECT_SUFFIX)
        .then(|| Self::get_level(name))
        .flatten();
    }

    Self::get_level(Self::find_of_strip(
      path
        .as_str()
        .strip_prefix(Self::STRIP_PREFIX)?
        .strip_suffix(Self::STRIP_SUFFIX)?,
    )?)
  }

  /// Returns the main gamedata file of `level`.
  ///
  /// # Errors
  ///
  /// Returns an error when the path is not a logical path, which cannot happen for a level's directory.
  pub(crate) fn get_level_file(level: &XrayLogicalPath) -> XrfResult<XrayLogicalPath> {
    level.join(LevelFile::FILE_NAME)
  }

  /// Returns the main file of the scene that `level` is built from.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`Self::get_level_file`].
  pub(crate) fn get_scene(level: &XrayLogicalPath) -> XrfResult<XrayLogicalPath> {
    XrayLogicalPath::new(&format!("{level}{}", Self::SCENE_SUFFIX))
  }

  /// Returns the sidecar of the scene that `level` is built from.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`Self::get_level_file`].
  pub(crate) fn get_sidecar(level: &XrayLogicalPath) -> XrfResult<XrayLogicalPath> {
    XrayLogicalPath::new(&format!(
      "{}{}",
      Self::get_scene(level)?,
      LevelSceneProvenance::SIDECAR_SUFFIX
    ))
  }

  /// Returns the path of a gamedata file relative to the directory of `level`, with `/` separators as in the level
  /// crates.
  ///
  /// # Errors
  ///
  /// Returns an error when the file is not in that directory.
  pub(crate) fn get_name(level: &XrayLogicalPath, path: &XrayLogicalPath) -> XrfResult<String> {
    path
      .strip_prefix(level.as_str())?
      .map(|name| name.replace('\\', "/"))
      .ok_or_else(|| XrfError::internal(format!("{path} does not stand in {level}")))
  }

  /// Returns the directory of the own textures of `level`, which its compile finds before the tree's.
  pub(crate) fn get_own_textures(level: &XrayLogicalPath) -> String {
    format!("{level}\\{}", Self::OWN_TEXTURES)
  }

  /// Returns the path of the image `name` among the own textures of `level`.
  ///
  /// # Errors
  ///
  /// Returns an error when `name` does not form a logical path.
  pub(crate) fn get_own_image(level: &XrayLogicalPath, name: &str) -> XrfResult<XrayLogicalPath> {
    XrayLogicalPath::new(&format!("{}\\{name}.dds", Self::get_own_textures(level)))
  }

  /// Returns whether the file at `path`, below a level's rawdata directory, is a part of its scene or one of its own
  /// textures.
  fn is_scene_file(path: &str) -> bool {
    match path.split_once('\\') {
      Some((directory, texture)) => directory == Self::OWN_TEXTURES && !texture.is_empty(),
      None => EditableLevelPart::is_part_file_name(path),
    }
  }

  /// Returns the level with the directory `name`; `None` when no directory can have that name.
  pub(crate) fn get_level(name: &str) -> Option<XrayLogicalPath> {
    XrayLogicalPath::new(&format!("{}{name}", Self::ROOT)).ok()
  }

  /// Finds the level of an impostor strip from its name after [`Self::STRIP_PREFIX`]. A decompile names each object
  /// after its level, so the level's name appears twice, as in `jupiter_jupiter_tree_0`.
  fn find_of_strip(name: &str) -> Option<&str> {
    name
      .match_indices('_')
      .map(|(end, _)| (&name[..end], &name[end + 1..]))
      .find(|(level, object)| object.strip_prefix(level).is_some_and(|number| number.starts_with('_')))
      .map(|(level, _)| level)
  }
}
