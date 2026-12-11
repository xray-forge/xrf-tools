use serde::Serialize;

use crate::record::rawdata::rawdata_seed::RawdataSeed;

/// The members of a [`RawdataRecord`](crate::record::RawdataRecord) written above its files.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct RawdataRecordHead<'a> {
  pub(super) schema: u32,
  pub(super) seed: &'a RawdataSeed,
}
