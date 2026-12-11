use xrf_collections::HashMap;
use xrf_error::XrfResult;
use xrf_job::JobScope;
use xrf_job::parallel::prelude::*;
use xrf_vfs::{XrayAsset, XrayLogicalPath, XraySearch};

use crate::compare::gamedata_compare_options::GamedataCompareOptions;
use crate::compare::gamedata_comparison::GamedataComparison;
use crate::compare::gamedata_difference::GamedataDifference;
use crate::compare::gamedata_match::GamedataMatch;
use crate::form::{ModelForm, SourceForm, SourceMatch};
use crate::rule::AssetRule;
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
  /// model, which is held to what the engine reads of it. Records and a repository's own files are no part of either.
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

    Ok(result)
  }

  /// How the bytes `ours` of the file at `path` stand to `theirs`.
  fn compare_file(path: &XrayLogicalPath, ours: &[u8], theirs: &[u8]) -> GamedataMatch {
    if ours == theirs {
      return GamedataMatch::Identical;
    }

    let reason: Option<String> = match AssetRule::of_asset(path) {
      AssetRule::Model => match ModelForm.compare(path, ours, theirs) {
        Ok(SourceMatch::Identical) => return GamedataMatch::Identical,
        Ok(SourceMatch::Equivalent { is_drawn_whole }) => return GamedataMatch::Equivalent { is_drawn_whole },
        Ok(SourceMatch::Different(reason)) => Some(reason),
        // A model that does not read is no match for one that does, nor for another that does not.
        Err(error) => Some(error.to_string()),
      },
      AssetRule::GameSpawn | AssetRule::Kept | AssetRule::Level | AssetRule::Particles | AssetRule::Spawn => None,
    };

    GamedataMatch::Different(GamedataDifference {
      path: path.clone(),
      size: ours.len() as u64,
      reference_size: theirs.len() as u64,
      reason,
    })
  }
}
