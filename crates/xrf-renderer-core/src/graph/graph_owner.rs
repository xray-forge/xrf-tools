use serde::Serialize;

/// Owner of a pass, by which the timer sums costs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum GraphOwner {
  /// The frame's own work, and the owner until `begin_owner` sets another.
  Frame,
  /// One view of a frame drawing several, by the caller's number for it.
  View(u32),
}
