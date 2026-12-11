use xrf_error::XrfResult;
use xrf_level::{
  LevelAiComparer, LevelAiFile, LevelCformComparer, LevelCformFile, LevelDetailsComparer, LevelDetailsFile,
};
use xrf_level_rawdata::parts::LevelBreakableConversion;
use xrf_spawn::AnySpawnFile;
use xrf_spawn_builder::{GameSpawnDifference, GameSpawnVerifier};
use xrf_vfs::XrayLogicalPath;

use crate::compare::level_map_comparer::LevelMapComparer;
use crate::form::{ModelForm, SourceForm, SourceMatch};
use crate::level::LevelPaths;
use crate::rule::AssetRule;

/// Compares two files of one path by what the engine reads of them, for the kinds whose bytes two compiles of one
/// source may write otherwise.
pub(crate) struct EngineComparer;

impl EngineComparer {
  /// How `ours` stands to `theirs`, other bytes for the file at `path`, or none for a kind told by its bytes alone.
  ///
  /// # Errors
  ///
  /// Returns an error when either does not read.
  pub(crate) fn compare(path: &XrayLogicalPath, ours: &[u8], theirs: &[u8]) -> XrfResult<Option<SourceMatch>> {
    match AssetRule::of_asset(path) {
      AssetRule::Model => ModelForm.compare(path, ours, theirs).map(Some),
      AssetRule::Spawn => Self::compare_spawns(ours, theirs),
      AssetRule::GameSpawn | AssetRule::Kept | AssetRule::Level | AssetRule::Particles => {
        Self::compare_level_files(path, ours, theirs)
      }
    }
  }

  fn compare_spawns(ours: &[u8], theirs: &[u8]) -> XrfResult<Option<SourceMatch>> {
    let [ours, theirs] = [ours, theirs].map(|bytes| AnySpawnFile::read_from_bytes(bytes.to_vec()));

    Ok(match (ours?, theirs?) {
      (AnySpawnFile::Game(ours), AnySpawnFile::Game(theirs)) => Some(Self::to_match(
        &GameSpawnVerifier::verify(&ours, &theirs)
          .iter()
          .map(GameSpawnDifference::to_string)
          .collect::<Vec<_>>(),
      )),
      _ => None,
    })
  }

  /// Compares the files of a level its compile computes anew. Its render geometry and its light maps are told by their
  /// bytes: no comparison says of them that two are drawn alike.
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

    Ok(Some(Self::to_match(&differences)))
  }

  fn to_match(differences: &[String]) -> SourceMatch {
    if differences.is_empty() {
      SourceMatch::Equivalent { is_drawn_whole: false }
    } else {
      SourceMatch::Different(differences.join("; "))
    }
  }
}
