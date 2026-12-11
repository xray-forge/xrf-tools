use xrf_job::JobHandle;

use crate::rule::AssetExclusion;

/// How a comparison of two gamedata trees runs.
#[derive(Clone, Default)]
pub struct GamedataCompareOptions {
  pub job: JobHandle,
  /// What to leave out of both.
  pub excluded: Vec<AssetExclusion>,
}
