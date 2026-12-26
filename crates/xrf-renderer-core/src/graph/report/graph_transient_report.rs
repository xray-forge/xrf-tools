use serde::Serialize;

/// Transient in a graph's report: its slot, the first and last pass using it, and its size.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GraphTransientReport {
  pub label: String,
  pub is_texture: bool,
  pub ordinal: usize,
  pub first: usize,
  pub last: usize,
  pub bytes: u64,
}
