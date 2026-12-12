use xrf_editable_level::EditableLevelPart;
use xrf_error::{XrfError, XrfResult};
use xrf_level::LevelFile;
use xrf_level_rawdata::LevelSceneProvenance;
use xrf_vfs::XrayLogicalPath;

/// Where the two trees hold a level, which a unit names by its directory in the gamedata, `levels/jupiter`.
///
/// Rawdata holds its scene where the SDK does: `levels/jupiter.level` with its sidecar, the parts in `levels/jupiter/`,
/// the objects in `objects/levels/jupiter/`, and the impostor strips cut for them under `textures/lod/`. Its own
/// textures, which its compile finds before the tree's, stand in `levels/jupiter/textures/`.
pub(crate) struct LevelPaths;

impl LevelPaths {
  const ROOT: &'static str = "levels\\";
  const OBJECTS_ROOT: &'static str = "objects\\levels\\";

  /// The directory of a level's own textures below its parts.
  const OWN_TEXTURES: &'static str = "textures";

  /// What the strip of a level's own object is named by, the object's reference with its directories joined by `_`.
  const STRIP_PREFIX: &'static str = "textures\\lod\\lod_levels_";

  const SCENE_SUFFIX: &'static str = ".level";
  const OBJECT_SUFFIX: &'static str = ".object";
  const STRIP_SUFFIX: &'static str = ".dds";

  /// The level whose directory the gamedata file at `path` stands in, however deep.
  pub(crate) fn find_of_gamedata(path: &XrayLogicalPath) -> Option<XrayLogicalPath> {
    let (name, _) = path.as_str().strip_prefix(Self::ROOT)?.split_once('\\')?;

    Self::get_level(name)
  }

  /// The level the gamedata file at `path` is the main file of, `levels/<name>/level`, by which a directory is told for
  /// a level's.
  pub(crate) fn find_of_level_file(path: &XrayLogicalPath) -> Option<XrayLogicalPath> {
    Self::find_of_gamedata(path).filter(|level| Self::get_level_file(level).is_ok_and(|file| file == *path))
  }

  /// The level the rawdata file at `path` is a source of.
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

  /// The gamedata's main file of `level`.
  ///
  /// # Errors
  ///
  /// Returns an error when the path is no logical one, which a level's directory always gives.
  pub(crate) fn get_level_file(level: &XrayLogicalPath) -> XrfResult<XrayLogicalPath> {
    level.join(LevelFile::FILE_NAME)
  }

  /// The main file of the scene `level` is built from.
  ///
  /// # Errors
  ///
  /// As [`Self::get_level_file`].
  pub(crate) fn get_scene(level: &XrayLogicalPath) -> XrfResult<XrayLogicalPath> {
    XrayLogicalPath::new(&format!("{level}{}", Self::SCENE_SUFFIX))
  }

  /// The sidecar of the scene `level` is built from.
  ///
  /// # Errors
  ///
  /// As [`Self::get_level_file`].
  pub(crate) fn get_sidecar(level: &XrayLogicalPath) -> XrfResult<XrayLogicalPath> {
    XrayLogicalPath::new(&format!(
      "{}{}",
      Self::get_scene(level)?,
      LevelSceneProvenance::SIDECAR_SUFFIX
    ))
  }

  /// The path of the gamedata file at `path` in the directory of `level`, `/` between directories, as the level crates
  /// name it.
  ///
  /// # Errors
  ///
  /// Returns an error when the file does not stand there.
  pub(crate) fn get_name(level: &XrayLogicalPath, path: &XrayLogicalPath) -> XrfResult<String> {
    path
      .strip_prefix(level.as_str())?
      .map(|name| name.replace('\\', "/"))
      .ok_or_else(|| XrfError::internal(format!("{path} does not stand in {level}")))
  }

  /// The directory of the own textures of `level`, which its compile finds before the tree's.
  pub(crate) fn get_own_textures(level: &XrayLogicalPath) -> String {
    format!("{level}\\{}", Self::OWN_TEXTURES)
  }

  /// The image of the texture `name` among the own textures of `level`.
  ///
  /// # Errors
  ///
  /// Returns an error when `name` makes no logical path.
  pub(crate) fn get_own_image(level: &XrayLogicalPath, name: &str) -> XrfResult<XrayLogicalPath> {
    XrayLogicalPath::new(&format!("{}\\{name}.dds", Self::get_own_textures(level)))
  }

  /// Whether the file at `path` below a level's directory in rawdata is of its scene: a part, or one of its own
  /// textures.
  fn is_scene_file(path: &str) -> bool {
    match path.split_once('\\') {
      Some((directory, texture)) => directory == Self::OWN_TEXTURES && !texture.is_empty(),
      None => EditableLevelPart::is_part_file_name(path),
    }
  }

  /// The level whose directory is `name`, if it is one a directory could have.
  pub(crate) fn get_level(name: &str) -> Option<XrayLogicalPath> {
    XrayLogicalPath::new(&format!("{}{name}", Self::ROOT)).ok()
  }

  /// The level an impostor strip is of, by its name after [`Self::STRIP_PREFIX`]. A decompile names each object of a
  /// level after it, so the level's name stands there twice, `jupiter_jupiter_tree_0`.
  fn find_of_strip(name: &str) -> Option<&str> {
    name
      .match_indices('_')
      .map(|(end, _)| (&name[..end], &name[end + 1..]))
      .find(|(level, object)| object.strip_prefix(level).is_some_and(|number| number.starts_with('_')))
      .map(|(level, _)| level)
  }
}
