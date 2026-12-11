use xrf_collections::HashMap;
use xrf_error::XrfResult;
use xrf_job::JobScope;
use xrf_job::parallel::prelude::*;
use xrf_vfs::{XrayAsset, XrayLogicalPath, XraySearch};

use crate::compare::gamedata_compare_options::GamedataCompareOptions;
use crate::compare::gamedata_comparison::GamedataComparison;
use crate::compare::gamedata_difference::GamedataDifference;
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

  /// Holds every file `gamedata` reaches to the one `reference` reaches under the same path, byte for byte. Records and
  /// a repository's own files are no part of either.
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

    result.different = pairs
      .par_iter()
      .map(|(ours, theirs)| {
        options.job.check_cancelled()?;

        let path: &XrayLogicalPath = ours.get_logical_path();
        let [ours, theirs] = [gamedata.read_asset(ours)?, reference.read_asset(theirs)?];

        scope.advance();

        Ok((ours != theirs).then(|| GamedataDifference {
          path: path.clone(),
          size: ours.len() as u64,
          reference_size: theirs.len() as u64,
        }))
      })
      .collect::<XrfResult<Vec<Option<GamedataDifference>>>>()?
      .into_iter()
      .flatten()
      .collect();
    result.identical = pairs.len() - result.different.len();

    Ok(result)
  }
}
