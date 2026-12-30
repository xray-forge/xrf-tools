use xrf_job::JobHandle;

use crate::rule::AssetPattern;

/// Options of a comparison of two gamedata trees.
#[derive(Clone, Default)]
pub struct GamedataCompareOptions {
  pub job: JobHandle,
  /// Files left out of both trees.
  pub excluded: Vec<AssetPattern>,
}
