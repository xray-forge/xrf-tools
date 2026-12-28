use xray_spawn_builder::GameSpawnOptions;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::UnpackedDirectory;
use xrf_ltx::{Ltx, LtxRecordWriter, LtxSectionWrite, LtxWrite, Section};
use xrf_vfs::XrayLogicalPath;

use crate::rule::AssetRule;

/// Rawdata source of a game spawn that its levels build: the levels, and the one the actor starts on. It is the file
/// `game_spawn.ltx` in the directory named as the spawn, such as `spawns/all.spawn/game_spawn.ltx`.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct GameSpawnRecipe {
  /// Levels the spawn covers, by directory name.
  pub(crate) levels: Vec<String>,
  /// Level the actor starts on, when it is not the actor's own level.
  pub(crate) start: Option<String>,
}

impl GameSpawnRecipe {
  const FILE_NAME: &'static str = "game_spawn.ltx";
  const SECTION: &'static str = "game_spawn";
  const LEVELS: &'static str = "levels";
  const START: &'static str = "start";

  /// Finds the spawn whose recipe is the rawdata file at `path`.
  pub(crate) fn find_asset(path: &XrayLogicalPath) -> Option<XrayLogicalPath> {
    path
      .parent()
      .filter(|asset| path.file_name() == Self::FILE_NAME && AssetRule::of_asset(asset) == AssetRule::Spawn)
  }

  /// Returns the rawdata path of the recipe of the spawn at `asset`.
  ///
  /// # Errors
  ///
  /// Returns an error when the path is not a logical path, which cannot happen for a spawn.
  pub(crate) fn get_path(asset: &XrayLogicalPath) -> XrfResult<XrayLogicalPath> {
    asset.join(Self::FILE_NAME)
  }

  /// Reads a recipe.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are not LTX, or name no level.
  pub(crate) fn read_from_bytes(bytes: Vec<u8>) -> XrfResult<Self> {
    let mut directory: UnpackedDirectory = UnpackedDirectory::default();

    directory.insert(Self::FILE_NAME, bytes);

    let ltx: Ltx = Ltx::read_from_unpacked(&directory, Self::FILE_NAME)?;
    let section: &Section = ltx
      .section(Self::SECTION)
      .ok_or_else(|| XrfError::invalid(format!("{} has no [{}]", Self::FILE_NAME, Self::SECTION)))?;
    let levels: Vec<String> = section
      .get(Self::LEVELS)
      .unwrap_or_default()
      .split(',')
      .map(|level| level.trim().to_lowercase())
      .filter(|level| !level.is_empty())
      .collect();

    if levels.is_empty() {
      return Err(XrfError::invalid(format!(
        "{} names no level under {}",
        Self::FILE_NAME,
        Self::LEVELS
      )));
    }

    Ok(Self {
      levels,
      start: section
        .get(Self::START)
        .map(|start| start.trim().to_lowercase())
        .filter(|start| !start.is_empty()),
    })
  }

  /// Returns the recipe as the bytes of its LTX file.
  ///
  /// # Errors
  ///
  /// Returns an error when the text cannot be encoded.
  pub(crate) fn to_bytes(&self) -> XrfResult<Vec<u8>> {
    let mut ltx: LtxRecordWriter = LtxRecordWriter::new();

    ltx
      .with_section(Self::SECTION)
      .set(Self::LEVELS, self.levels.join(", "))
      .set_optional(Self::START, self.start.as_deref());

    ltx.into_bytes()
  }

  pub(crate) fn get_options(&self) -> GameSpawnOptions {
    GameSpawnOptions {
      start: self.start.clone(),
      ..GameSpawnOptions::default()
    }
  }
}
