use xray_level::{
  LevelAiComparer, LevelAiFile, LevelCformComparer, LevelCformFile, LevelDetailsComparer, LevelDetailsFile,
};
use xray_level_rawdata::parts::LevelBreakableConversion;
use xray_spawn::{AlifeObject, AnySpawnFile, LevelSpawnFile, LevelSpawnObject};
use xray_spawn_builder::{GameSpawnDifference, GameSpawnVerifier};
use xrf_error::XrfResult;
use xrf_vfs::XrayLogicalPath;

use crate::compare::level_map_comparer::LevelMapComparer;
use crate::form::{ModelForm, SourceForm, SourceMatch};
use crate::level::LevelPaths;
use crate::rule::AssetRule;

/// Compares two files of one path by what the engine reads of them, for kinds whose bytes can differ between two
/// compiles of one source.
pub(crate) struct EngineComparer;

impl EngineComparer {
  /// Compares two files at `path` whose bytes differ. Returns `None` for a kind that is compared by its bytes alone.
  ///
  /// # Errors
  ///
  /// Returns an error when either file does not read.
  pub(crate) fn compare(path: &XrayLogicalPath, ours: &[u8], theirs: &[u8]) -> XrfResult<Option<SourceMatch>> {
    match AssetRule::of_asset(path) {
      AssetRule::Model => ModelForm.compare(path, ours, theirs).map(Some),
      AssetRule::Spawn => Self::compare_spawns(path, ours, theirs, |_, _| false),
      AssetRule::GameSpawn | AssetRule::Kept | AssetRule::Level | AssetRule::Particles => {
        Self::compare_level_files(path, ours, theirs)
      }
    }
  }

  /// Compares two spawns at `path`: a game spawn by [`GameSpawnVerifier::verify_opt`], and a level's by
  /// [`GameSpawnVerifier::verify_entities`]. The position and angles of an entity are ignored when `is_placed_alike`
  /// returns `true` for its level's name and its own.
  ///
  /// # Errors
  ///
  /// Returns an error when either spawn does not read, or an entity of a level's spawn is not of the class its section
  /// names.
  pub(crate) fn compare_spawns(
    path: &XrayLogicalPath,
    ours: &[u8],
    theirs: &[u8],
    is_placed_alike: impl Fn(&str, &str) -> bool,
  ) -> XrfResult<Option<SourceMatch>> {
    let [ours, theirs] = [ours, theirs].map(|bytes| AnySpawnFile::read_from_bytes(bytes.to_vec()));
    let differences: Vec<GameSpawnDifference> = match (ours?, theirs?) {
      (AnySpawnFile::Game(ours), AnySpawnFile::Game(theirs)) => {
        GameSpawnVerifier::verify_opt(&ours, &theirs, is_placed_alike)
      }
      (AnySpawnFile::Level(ours), AnySpawnFile::Level(theirs)) => {
        let level: String = LevelPaths::find_of_gamedata(path)
          .map(|level| level.file_name().to_owned())
          .unwrap_or_default();
        let read = |spawn: &LevelSpawnFile| -> XrfResult<Vec<AlifeObject>> {
          spawn.objects.iter().map(LevelSpawnObject::read_alife_object).collect()
        };

        GameSpawnVerifier::verify_entities(&read(&ours)?, &read(&theirs)?, |entity| {
          is_placed_alike(&level, &entity.header.name)
        })
        .into_iter()
        .collect()
      }
      _ => return Ok(None),
    };

    Ok(Some(Self::match_differences(
      &differences
        .iter()
        .map(GameSpawnDifference::to_string)
        .collect::<Vec<_>>(),
    )))
  }

  /// Compares two files of a level that its compile computes. Returns `None` for render geometry and lightmaps, which
  /// are compared by bytes alone.
  fn compare_level_files(path: &XrayLogicalPath, ours: &[u8], theirs: &[u8]) -> XrfResult<Option<SourceMatch>> {
    let Some(level) = LevelPaths::find_of_gamedata(path) else {
      return Ok(None);
    };
    let name: String = LevelPaths::get_name(&level, path)?;
    let differences: Vec<String> = match name.as_str() {
      LevelAiFile::FILE_NAME => LevelAiComparer::list_differences(
        &LevelAiFile::read_with_nodes_from_bytes(ours.to_vec())?,
        &LevelAiFile::read_with_nodes_from_bytes(theirs.to_vec())?,
      ),
      LevelCformFile::FILE_NAME => LevelCformComparer::list_differences(
        &LevelCformFile::read_geometry_from_bytes(ours.to_vec())?,
        &LevelCformFile::read_geometry_from_bytes(theirs.to_vec())?,
      ),
      LevelDetailsFile::FILE_NAME => LevelDetailsComparer::list_differences(
        &LevelDetailsFile::read_from_bytes(ours.to_vec())?,
        &LevelDetailsFile::read_from_bytes(theirs.to_vec())?,
      ),
      LevelMapComparer::FILE_NAME => LevelMapComparer::list_differences(ours, theirs)?,
      _ if LevelBreakableConversion::is_part_path(&name) => return ModelForm.compare(path, ours, theirs).map(Some),
      _ => return Ok(None),
    };

    Ok(Some(Self::match_differences(&differences)))
  }

  fn match_differences(differences: &[String]) -> SourceMatch {
    if differences.is_empty() {
      SourceMatch::Equivalent { is_drawn_whole: false }
    } else {
      SourceMatch::Different(differences.join("; "))
    }
  }
}
