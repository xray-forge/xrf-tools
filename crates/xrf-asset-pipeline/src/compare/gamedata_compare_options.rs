use xrf_job::JobHandle;

use crate::rule::AssetPattern;

/// How a comparison of two gamedata trees runs.
#[derive(Clone, Default)]
pub struct GamedataCompareOptions {
  pub job: JobHandle,
  /// What to leave out of both.
  pub excluded: Vec<AssetPattern>,
}
