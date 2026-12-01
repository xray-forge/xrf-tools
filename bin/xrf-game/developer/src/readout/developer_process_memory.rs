/// What the game's process holds of the machine's memory as the readout and the graphics panel show it: its private
/// commit, the pages charged to it alone whether resident or paged out (Task Manager's "Commit size"), and its private
/// working set, those of them resident now (Task Manager's "Memory"). Each is none where it could not be read.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DeveloperProcessMemory {
  /// Bytes committed to the process alone.
  pub committed: Option<u64>,
  /// Bytes of the process's own resident in memory.
  pub working_set: Option<u64>,
}
