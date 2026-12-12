use std::collections::BTreeMap;

use xrf_collections::HashMap;
use xrf_error::XrfResult;
use xrf_job::parallel::prelude::*;
use xrf_job::{JobHandle, JobScope};
use xrf_vfs::{XrayAsset, XrayLogicalPath, XraySearch};

use crate::compare::engine_comparer::EngineComparer;
use crate::compare::gamedata_compare_options::GamedataCompareOptions;
use crate::compare::gamedata_comparison::GamedataComparison;
use crate::compare::gamedata_difference::GamedataDifference;
use crate::compare::gamedata_match::GamedataMatch;
use crate::compare::level_light_comparer::LevelLightComparer;
use crate::form::SourceMatch;
use crate::tree::AssetListing;

/// Compares what two gamedata trees hold, file by file.
pub struct GamedataComparer;

impl GamedataComparer {
  /// [`Self::compare_opt`] with nothing left out.
  ///
  /// # Errors
  ///
  /// As [`Self::compare_opt`].
  pub fn compare(gamedata: &XraySearch, reference: &XraySearch) -> XrfResult<GamedataComparison> {
    Self::compare_opt(gamedata, reference, &GamedataCompareOptions::default())
  }

  /// Holds every file `gamedata` reaches to the one `reference` reaches under the same path: byte for byte, but for a
  /// model, a game spawn and a level's AI map, collision, details and map, which are held to what the engine reads of
  /// them. Records and a repository's own files are no part of either.
  ///
  /// # Errors
  ///
  /// Returns an error when a source of either did not open, a file cannot be read, or the job is cancelled.
  pub fn compare_opt(
    gamedata: &XraySearch,
    reference: &XraySearch,
    options: &GamedataCompareOptions,
  ) -> XrfResult<GamedataComparison> {
    let mut result: GamedataComparison = GamedataComparison::default();
    let mut keep = |assets: Vec<XrayAsset>| -> Vec<XrayAsset> {
      let listed: usize = assets.len();
      let kept: Vec<XrayAsset> = assets
        .into_iter()
        .filter(|asset| {
          !options
            .excluded
            .iter()
            .any(|exclusion| exclusion.matches(asset.get_logical_path()))
        })
        .collect();

      result.excluded += listed - kept.len();

      kept
    };
    let ours: Vec<XrayAsset> = keep(AssetListing::of(gamedata)?.assets);
    let theirs: Vec<XrayAsset> = keep(AssetListing::of(reference)?.assets);
    let mut unmatched: HashMap<&XrayLogicalPath, &XrayAsset> =
      theirs.iter().map(|asset| (asset.get_logical_path(), asset)).collect();
    let mut pairs: Vec<(&XrayAsset, &XrayAsset)> = Vec::new();

    for asset in &ours {
      match unmatched.remove(asset.get_logical_path()) {
        Some(theirs) => pairs.push((asset, theirs)),
        None => result.extra.push(asset.get_logical_path().clone()),
      }
    }

    result.missing = unmatched.into_keys().cloned().collect();
    result.missing.sort_unstable();

    let scope: JobScope = options.job.enter("compare", Some(pairs.len() as u64));

    let compared: Vec<GamedataMatch> = pairs
      .par_iter()
      // A model takes a thousand times what a configuration does, so each file is a share of its own.
      .with_max_len(1)
      .map(|(ours, theirs)| {
        options.job.check_cancelled()?;

        let path: &XrayLogicalPath = ours.get_logical_path();
        let [ours, theirs] = [gamedata.read_asset(ours)?, reference.read_asset(theirs)?];

        scope.advance();

        Ok(Self::compare_file(path, &ours, &theirs))
      })
      .collect::<XrfResult<_>>()?;

    for outcome in compared {
      match outcome {
        GamedataMatch::Identical => result.identical += 1,
        GamedataMatch::Equivalent { is_drawn_whole } => {
          result.equivalent += 1;
          result.drawn_whole += usize::from(is_drawn_whole);
        }
        GamedataMatch::Different(difference) => result.different.push(difference),
      }
    }

    Self::measure_light(gamedata, reference, &options.job, &mut result.different)?;

    Ok(result)
  }

  /// Names how far apart the light lies of each level whose render geometry or lightmaps differ
  /// ([`LevelLightComparer`]), as the reason the first of those files differs; the others name that one. They stay
  /// differences: no bar is yet set for how far apart two bakes may lie.
  ///
  /// # Errors
  ///
  /// Returns an error when a level's directory is not a logical path, or the job is cancelled.
  fn measure_light(
    gamedata: &XraySearch,
    reference: &XraySearch,
    job: &JobHandle,
    different: &mut [GamedataDifference],
  ) -> XrfResult {
    // Each level's light files that differ and were not compared otherwise, by their indices, in path order.
    let mut levels: BTreeMap<&str, Vec<usize>> = BTreeMap::new();

    for (index, difference) in different.iter().enumerate() {
      if let Some((directory, name)) = difference.path.as_str().rsplit_once('\\')
        && difference.reason.is_none()
        && LevelLightComparer::is_light_file(name)
      {
        levels.entry(directory).or_default().push(index);
      }
    }

    let measured: Vec<(Vec<usize>, String)> = levels
      .into_iter()
      .map(|(directory, mut files)| {
        files.sort_unstable_by(|one, other| different[*one].path.cmp(&different[*other].path));

        Ok((XrayLogicalPath::new(directory)?, files))
      })
      .collect::<XrfResult<Vec<_>>>()?
      .into_par_iter()
      .map(|(level, files)| {
        job.check_cancelled()?;

        let read = |search: &XraySearch, name: &str| -> XrfResult<Option<Vec<u8>>> {
          search
            .find(level.join(name)?.as_str())?
            .map(|asset| search.read_asset(&asset))
            .transpose()
        };
        let reason: String =
          match LevelLightComparer::compare(|name| read(gamedata, name), |name| read(reference, name)) {
            Ok(Some(comparison)) => comparison.to_string(),
            Ok(None) => {
              String::from("its level's geometry or a surface's kind of light differs, so its light is not compared")
            }
            // A level whose files do not read is no match for one that does, nor for another that does not.
            Err(error) => error.to_string(),
          };

        Ok((files, reason))
      })
      .collect::<XrfResult<_>>()?;

    for (files, reason) in measured {
      let first: XrayLogicalPath = different[files[0]].path.clone();

      different[files[0]].reason = Some(reason);

      for index in &files[1..] {
        different[*index].reason = Some(format!("its level's light is measured on {first}"));
      }
    }

    Ok(())
  }

  /// How the bytes `ours` of the file at `path` stand to `theirs`.
  fn compare_file(path: &XrayLogicalPath, ours: &[u8], theirs: &[u8]) -> GamedataMatch {
    if ours == theirs {
      return GamedataMatch::Identical;
    }

    let reason: Option<String> = match EngineComparer::compare(path, ours, theirs) {
      Ok(Some(SourceMatch::Identical)) => return GamedataMatch::Identical,
      Ok(Some(SourceMatch::Equivalent { is_drawn_whole })) => return GamedataMatch::Equivalent { is_drawn_whole },
      Ok(Some(SourceMatch::Different(reason))) => Some(reason),
      Ok(None) => None,
      // A file that does not read is no match for one that does, nor for another that does not.
      Err(error) => Some(error.to_string()),
    };

    GamedataMatch::Different(GamedataDifference {
      path: path.clone(),
      size: ours.len() as u64,
      reference_size: theirs.len() as u64,
      reason,
    })
  }
}
