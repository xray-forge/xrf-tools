use serde::Serialize;

/// Memory of one process, in bytes.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessMemory {
  /// Memory charged to this process alone, resident or not, which a leak grows: the private commit on Windows (Task
  /// Manager's "Commit size"), the physical footprint on macOS (Activity Monitor's "Memory").
  pub committed: u64,
  /// Physical memory the process occupies, shared pages included.
  pub working_set: u64,
  /// Physical memory no other process shares (Task Manager's "Memory"). Absent on macOS and before Windows 10 1809.
  pub private_working_set: Option<u64>,
}
