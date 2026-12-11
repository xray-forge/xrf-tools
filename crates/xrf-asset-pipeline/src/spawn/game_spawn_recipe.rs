use xrf_error::{XrfError, XrfResult};
use xrf_fs::UnpackedDirectory;
use xrf_ltx::{Ltx, LtxRecordWriter, LtxSectionWrite, LtxWrite, Section};
use xrf_spawn_builder::GameSpawnOptions;
use xrf_vfs::XrayLogicalPath;

use crate::rule::AssetRule;

/// What rawdata holds a game's spawn as where its levels build it: which ones, and where the actor starts. It stands in
/// the directory a spawn's objects would, `spawns/all.spawn/game_spawn.ltx`.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct GameSpawnRecipe {
  /// The levels the spawn covers, by the names of their directories.
  pub(crate) levels: Vec<String>,
  /// The level the actor starts on, where it is not the actor's own.
  pub(crate) start: Option<String>,
}

impl GameSpawnRecipe {
  const FILE_NAME: &'static str = "game_spawn.ltx";
  const SECTION: &'static str = "game_spawn";
  const LEVELS: &'static str = "levels";
  const START: &'static str = "start";

  /// The spawn the rawdata file at `path` is the recipe of.
  pub(crate) fn find_asset(path: &XrayLogicalPath) -> Option<XrayLogicalPath> {
    path
      .parent()
      .filter(|asset| path.file_name() == Self::FILE_NAME && AssetRule::of_asset(asset) == AssetRule::Spawn)
  }

  /// Where rawdata holds the recipe of the spawn at `asset`.
  ///
  /// # Errors
  ///
  /// Returns an error when the path is no logical one, which a spawn's always gives.
  pub(crate) fn get_path(asset: &XrayLogicalPath) -> XrfResult<XrayLogicalPath> {
    asset.join(Self::FILE_NAME)
  }

  /// Reads a recipe.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are no LTX, or name no level.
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

  /// The recipe as rawdata holds it.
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
