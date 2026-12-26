use serde::Serialize;

use crate::compile::GamedataProfile;

/// Members of a [`BuildRecord`](crate::record::BuildRecord) written before its units.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct BuildRecordHead<'a> {
  pub(super) schema: u32,
  pub(super) tool: &'a str,
  pub(super) profile: GamedataProfile,
}
