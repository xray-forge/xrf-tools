use std::fmt::{Display, Formatter, Result as FmtResult};

use xrf_extension::XrayExtensionOf;
use xrf_fs::HostRelativePath;
use xrf_vfs::XrayLogicalPath;

use crate::form::ModelForm;
use crate::level::LevelPaths;
use crate::record::RecordPath;
use crate::rule::asset_refusal::AssetRefusal;
use crate::rule::asset_rule::AssetRule;
use crate::spawn::GameSpawnRecipe;

/// Smallest thing converted at once: a gamedata file or a level's directory, with its rule.
///
/// Every file of either tree belongs to exactly one unit, decided by its path alone, or is refused by name. This works
/// because a source directory has the name of its file, which no gamedata can have beside that file, and because no
/// game file lies where the SDK keeps objects. A level's scene shares the level's directory with the files it does not
/// give, each a unit of its own.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct AssetUnit {
  pub(crate) asset: XrayLogicalPath,
  pub(crate) rule: AssetRule,
}

impl AssetUnit {
  /// Name ending of every record and sidecar.
  const RECORD_SUFFIX: &'static str = ".xrf.json";

  /// Extensions of the SDK's sources, which are not game files. Keeping one as a game file would change its meaning
  /// once a rule compiles it.
  const SOURCE_EXTENSIONS: [&'static str; 3] = ["object", "level", "part"];

  pub(crate) fn new(asset: &XrayLogicalPath, rule: AssetRule) -> Self {
    Self {
      asset: asset.clone(),
      rule,
    }
  }

  /// Returns the unit of the gamedata file at `path`.
  ///
  /// # Errors
  ///
  /// Returns a refusal naming the file when no rule takes it, or no host can store it under its name.
  pub(crate) fn of_gamedata(path: &XrayLogicalPath) -> Result<Self, AssetRefusal> {
    Self::ensure_game_file(path)?;

    if let Some(level) = LevelPaths::find_of_source(path) {
      return Err(AssetRefusal::new(
        path,
        format!("it stands where rawdata holds what {level} is built from"),
      ));
    }

    match Self::find_directory(path) {
      Some(directory) => Err(AssetRefusal::new(
        path,
        format!(
          "it stands in a directory named as a file is, {}, which rawdata holds that file as",
          directory.asset
        ),
      )),
      None => Ok(Self::new(path, AssetRule::of_asset(path))),
    }
  }

  /// Returns the unit of the rawdata file at `path`: the level, model or game spawn it is a source of, the file whose
  /// source directory it is in, or the file itself, kept as it is.
  ///
  /// # Errors
  ///
  /// Returns a refusal naming the file when no rule reads it.
  pub(crate) fn of_rawdata(path: &XrayLogicalPath) -> Result<Self, AssetRefusal> {
    if let Some(level) = LevelPaths::find_of_source(path) {
      Self::ensure_writable(path)?;

      return Ok(Self::new(&level, AssetRule::Level));
    }

    if let Some(model) = ModelForm::find_asset(path) {
      Self::ensure_writable(path)?;

      return Ok(Self::new(&model, AssetRule::Model));
    }

    Self::ensure_game_file(path)?;

    if let Some(spawn) = GameSpawnRecipe::find_asset(path) {
      return Ok(Self::new(&spawn, AssetRule::GameSpawn));
    }

    let Some(unit) = Self::find_directory(path) else {
      return Ok(Self::new(path, AssetRule::Kept));
    };

    if path.parent().as_ref() == Some(&unit.asset)
      && unit
        .rule
        .get_source_form()
        .is_some_and(|form| form.holds(&unit.asset, path.file_name()))
    {
      Ok(unit)
    } else {
      Err(AssetRefusal::new(
        path,
        format!("it is none of the files {} is compiled from", unit.asset),
      ))
    }
  }

  /// Finds the level that the unit is, or whose directory it is in.
  pub(crate) fn find_level(&self) -> Option<XrayLogicalPath> {
    match self.rule {
      AssetRule::Level => Some(self.asset.clone()),
      _ => LevelPaths::find_of_gamedata(&self.asset),
    }
  }

  /// Finds the unit whose source directory contains `path`, at any depth.
  fn find_directory(path: &XrayLogicalPath) -> Option<Self> {
    let mut directory: Option<XrayLogicalPath> = path.parent();

    while let Some(asset) = directory {
      let rule: AssetRule = AssetRule::of_asset(&asset);

      if rule
        .get_source_form()
        .is_some_and(|form| form.get_directory(&asset).is_ok_and(|directory| directory == asset))
      {
        return Some(Self::new(&asset, rule));
      }

      directory = asset.parent();
    }

    None
  }

  /// Refuses a file that is not a game file in either tree.
  fn ensure_game_file(path: &XrayLogicalPath) -> Result<(), AssetRefusal> {
    if path.file_name().ends_with(Self::RECORD_SUFFIX) {
      return Err(AssetRefusal::new(path, "it is a record of the tools, not a game file"));
    }

    if XrayExtensionOf::of(path.as_str())
      .as_str()
      .is_some_and(|extension| Self::SOURCE_EXTENSIONS.contains(&extension))
    {
      return Err(AssetRefusal::new(
        path,
        "it is an SDK source no rule compiles where it stands",
      ));
    }

    Self::ensure_writable(path)
  }

  /// Refuses a file from an archive or another host's tree whose name this host cannot store.
  fn ensure_writable(path: &XrayLogicalPath) -> Result<(), AssetRefusal> {
    HostRelativePath::new_file(path.as_str(), "Asset")
      .map(|_| ())
      .map_err(|error| AssetRefusal::new(path, error.to_string()))
  }
}

impl Display for AssetUnit {
  /// Writes the unit's record key.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
    write!(formatter, "{}:{}", self.rule.as_str(), RecordPath::from(&self.asset))
  }
}
