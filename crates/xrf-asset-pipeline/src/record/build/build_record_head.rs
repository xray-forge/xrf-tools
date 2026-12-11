use serde::Serialize;

/// The members of a [`BuildRecord`](crate::record::BuildRecord) written above its units.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct BuildRecordHead<'a> {
  pub(super) schema: u32,
  pub(super) tool: &'a str,
}
