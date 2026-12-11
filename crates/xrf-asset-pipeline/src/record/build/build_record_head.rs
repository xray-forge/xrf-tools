use serde::Serialize;

use crate::compile::GamedataProfile;

/// The members of a [`BuildRecord`](crate::record::BuildRecord) written above its units.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct BuildRecordHead<'a> {
  pub(super) schema: u32,
  pub(super) tool: &'a str,
  pub(super) profile: GamedataProfile,
}
